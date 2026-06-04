//! Handlers POST /api/classify et POST /api/classify_binary.

use axum::{
    extract::{Multipart, State},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use pitch_detection::detector::mcleod::McLeodDetector;
use pitch_detection::detector::PitchDetector;
use serde::Serialize;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::mode::AppMode;
use crate::session;

const PITCH_SIZE: usize = 1024;
const PITCH_PADDING: usize = PITCH_SIZE / 2;
const PITCH_SAMPLE_RATE: usize = 16_000;
const POWER_THRESHOLD: f32 = 5.0;
const CLARITY_THRESHOLD: f32 = 0.7;
const FEMALE_THRESHOLD_HZ: f32 = 180.0;
const MALE_THRESHOLD_HZ: f32 = 150.0;

// ── Response types ────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ClassifyResponse {
    branch: Branch,
    gender: Gender,
}

#[derive(Debug, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Branch {
    Orgueil,
    Amour,
    Doute,
    Peur,
    Mefiance,
}

#[derive(Debug, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    Male,
    Female,
    Unknown,
}

#[derive(Debug, Serialize)]
pub struct BinaryClassifyResponse {
    answer: BinaryAnswer,
    transcript: String,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum BinaryAnswer {
    Yes,
    No,
    Ambiguous,
}

// ── Shared helpers ────────────────────────────────────────────────────────────

/// Extract the `audio` field bytes from a multipart request.
async fn extract_audio(mut multipart: Multipart) -> Result<Vec<u8>, StatusCode> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?
    {
        if field.name() == Some("audio") {
            return Ok(field
                .bytes()
                .await
                .map_err(|_| StatusCode::BAD_REQUEST)?
                .to_vec());
        }
    }
    Err(StatusCode::BAD_REQUEST)
}

// ── Handlers ─────────────────────────────────────────────────────────────────

pub async fn classify_handler(
    State(mode): State<AppMode>,
    headers: HeaderMap,
    multipart: Multipart,
) -> Result<Json<ClassifyResponse>, StatusCode> {
    let audio = extract_audio(multipart).await?;
    let seed = seed_from_headers(&headers);

    let gender = detect_gender(&audio).await;

    let branch = match mode {
        AppMode::Public => classify_public(&audio).await.unwrap_or(Branch::Doute),
        AppMode::FallbackLow => {
            let transcript = whisper_api(&audio).await.unwrap_or_default();
            classify_keywords(&transcript)
        }
        AppMode::FallbackZero | AppMode::Offline => classify_offline(seed),
    };

    Ok(Json(ClassifyResponse { branch, gender }))
}

// Cet endpoint est utilisé pour INT_4 uniquement en scénario v6.
// INT_1 a été supprimé de la machine à état v6.
pub async fn classify_binary_handler(
    State(mode): State<AppMode>,
    multipart: Multipart,
) -> Result<Json<BinaryClassifyResponse>, StatusCode> {
    let audio = extract_audio(multipart).await?;

    match mode {
        AppMode::Offline | AppMode::FallbackZero => Ok(Json(BinaryClassifyResponse {
            answer: BinaryAnswer::Ambiguous,
            transcript: String::new(),
        })),
        AppMode::FallbackLow | AppMode::Public => {
            let transcript = whisper_api(&audio).await.unwrap_or_default();
            let mut answer = classify_binary_keywords(&transcript);
            if answer == BinaryAnswer::Ambiguous && matches!(mode, AppMode::Public) {
                answer = claude_classify_binary(&transcript)
                    .await
                    .unwrap_or(BinaryAnswer::Ambiguous);
            }
            Ok(Json(BinaryClassifyResponse { answer, transcript }))
        }
    }
}

// ── Audio decoding / gender ───────────────────────────────────────────────────

/// Decode up to 3 s of WebM/Opus audio to mono f32 PCM at 16 kHz via ffmpeg.
async fn decode_to_pcm(audio: &[u8]) -> anyhow::Result<Vec<f32>> {
    let mut child = Command::new("ffmpeg")
        .args([
            "-v", "error", "-i", "pipe:0", "-f", "f32le", "-ar", "16000", "-ac", "1", "-t", "3",
            "pipe:1",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(audio).await?;
        // drop closes the pipe → ffmpeg sees EOF
    }

    let output = child.wait_with_output().await?;
    anyhow::ensure!(
        output.status.success(),
        "ffmpeg exited with {}",
        output.status
    );

    let bytes = output.stdout;
    anyhow::ensure!(
        bytes.len() % 4 == 0,
        "ffmpeg output length not a multiple of 4"
    );

    Ok(bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect())
}

/// Run McLeod pitch detection on PCM samples and apply gender thresholds.
/// Designed to be called from spawn_blocking — pure CPU work, no I/O.
pub fn pitch_to_gender(samples: &[f32]) -> Gender {
    if samples.len() < PITCH_SIZE {
        return Gender::Unknown;
    }

    let mut detector = McLeodDetector::<f32>::new(PITCH_SIZE, PITCH_PADDING);
    let mut frequencies: Vec<f32> = Vec::new();

    for window in samples.windows(PITCH_SIZE).step_by(PITCH_SIZE / 2) {
        if let Some(pitch) = detector.get_pitch(
            window,
            PITCH_SAMPLE_RATE,
            POWER_THRESHOLD,
            CLARITY_THRESHOLD,
        ) {
            frequencies.push(pitch.frequency);
        }
    }

    if frequencies.is_empty() {
        return Gender::Unknown;
    }

    frequencies.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = frequencies[frequencies.len() / 2];

    if median < MALE_THRESHOLD_HZ {
        Gender::Male
    } else if median > FEMALE_THRESHOLD_HZ {
        Gender::Female
    } else {
        Gender::Unknown
    }
}

/// Detect speaker gender by F0 analysis. Returns Unknown on any failure.
async fn detect_gender(audio: &[u8]) -> Gender {
    let pcm = match decode_to_pcm(audio).await {
        Ok(samples) => samples,
        Err(e) => {
            tracing::warn!("decode_to_pcm failed: {e:#}");
            return Gender::Unknown;
        }
    };

    match tokio::task::spawn_blocking(move || pitch_to_gender(&pcm)).await {
        Ok(gender) => gender,
        Err(e) => {
            tracing::warn!("pitch_to_gender panicked: {e}");
            Gender::Unknown
        }
    }
}

// ── Classification — question ouverte ────────────────────────────────────────

async fn classify_public(audio: &[u8]) -> anyhow::Result<Branch> {
    let transcript = whisper_api(audio).await?;
    claude_classify(&transcript).await
}

async fn whisper_api(audio: &[u8]) -> anyhow::Result<String> {
    let api_key = std::env::var("OPENAI_API_KEY")?;
    let base =
        std::env::var("OPENAI_API_BASE").unwrap_or_else(|_| "https://api.openai.com".to_string());
    let client = reqwest::Client::new();

    let part = reqwest::multipart::Part::bytes(audio.to_vec())
        .file_name("audio.webm")
        .mime_str("audio/webm")?;
    let form = reqwest::multipart::Form::new()
        .part("file", part)
        .text("model", "whisper-1");

    let resp = tokio::time::timeout(
        std::time::Duration::from_secs(7),
        client
            .post(format!("{base}/v1/audio/transcriptions"))
            .bearer_auth(api_key)
            .multipart(form)
            .send(),
    )
    .await??;

    let json: serde_json::Value = resp.json().await?;
    Ok(json["text"].as_str().unwrap_or("").to_string())
}

async fn claude_classify(transcript: &str) -> anyhow::Result<Branch> {
    let api_key = std::env::var("ANTHROPIC_API_KEY")?;
    let base = std::env::var("ANTHROPIC_API_BASE")
        .unwrap_or_else(|_| "https://api.anthropic.com".to_string());
    let client = reqwest::Client::new();

    let prompt = format!(
        "Classifie ce texte en UN SEUL registre parmi : orgueil, amour, doute, peur, mefiance.\n\
        Le texte est la réponse du spectateur à la question « Et toi, qu'est-ce que tu en attends ? » \
        (« en » désigne l'IA dans son avenir et son déploiement).\n\
        Distingue bien :\n\
        - orgueil = attente que l'IA permette une élévation personnelle ou collective\n\
        - amour = attente que l'IA serve les proches, la famille, les autres\n\
        - doute = incertitude ou neutralité face à l'avenir (\"je sais pas\", \"peut-être\", \"ça dépend\")\n\
        - peur = peur d'être remplacé, broyé, dépassé, rendu obsolète, surveillé\n\
        - mefiance = refus net, défiance, demande d'arrêt (\"ça ne devrait pas exister\", \"je m'en méfie\")\n\
        Réponds uniquement avec le mot en minuscules, rien d'autre.\n\nTexte : {transcript}"
    );

    let body = serde_json::json!({
        "model": "claude-haiku-4-5-20251001",
        "max_tokens": 10,
        "messages": [{"role": "user", "content": prompt}]
    });

    let resp = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        client
            .post(format!("{base}/v1/messages"))
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send(),
    )
    .await??;

    let json: serde_json::Value = resp.json().await?;
    let text = json["content"][0]["text"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_lowercase();

    parse_branch(&text).ok_or_else(|| anyhow::anyhow!("unknown branch: {text}"))
}

fn classify_keywords(transcript: &str) -> Branch {
    let text = transcript.to_lowercase();

    let scores = [
        (
            Branch::Orgueil,
            [
                "je",
                "moi",
                "mien",
                "mérite",
                "supérieur",
                "réussi",
                "accompli",
            ]
            .as_slice(),
        ),
        (
            Branch::Amour,
            [
                "amour",
                "aime",
                "eux",
                "elle",
                "lui",
                "ensemble",
                "coeur",
                "tendresse",
            ]
            .as_slice(),
        ),
        (
            Branch::Doute,
            [
                "doute",
                "peut-être",
                "sais pas",
                "incertain",
                "hésit",
                "pas sûr",
            ]
            .as_slice(),
        ),
        (
            Branch::Peur,
            [
                "peur",
                "effrayé",
                "inquiet",
                "angoisse",
                "terrifié",
                "crainte",
                // marqueurs v6 : peur du remplacement / obsolescence
                "remplacé",
                "broyé",
                "obsolète",
                "garder ma place",
                "garder mon travail",
                "garder mon emploi",
                "devenir inutile",
                "me dépasse",
                "être surveillé",
                "être contrôlé",
                "trop puissant",
                "trop intelligent",
            ]
            .as_slice(),
        ),
        (
            Branch::Mefiance,
            [
                "ment",
                "manipule",
                "méfie",
                "cache",
                "trahis",
                "suspect",
                // refus conditionnel (scénario v5)
                "ne le voudrais pas",
                "pas à ce prix",
                "pas comme ça",
                "qu'est-ce que tu veux",
                "en échange",
                "à quel prix",
                "pourquoi tu le voudrais",
                "je me méfie",
            ]
            .as_slice(),
        ),
    ];

    let (branch, score) = scores
        .iter()
        .map(|(b, keywords)| {
            let count = keywords.iter().filter(|kw| text.contains(**kw)).count();
            (*b, count)
        })
        .max_by_key(|(_, s)| *s)
        .unwrap_or((Branch::Doute, 0));

    if score == 0 {
        Branch::Doute
    } else {
        branch
    }
}

fn classify_offline(seed: u32) -> Branch {
    // Weighted random: Doute (30%), Orgueil (25%), Amour (20%), Peur (15%), Méfiance (10%)
    match seed % 100 {
        0..=29 => Branch::Doute,
        30..=54 => Branch::Orgueil,
        55..=74 => Branch::Amour,
        75..=89 => Branch::Peur,
        _ => Branch::Mefiance,
    }
}

/// Extrait la seed depuis le header X-Session-Id, ou génère une seed temporelle en fallback.
fn seed_from_headers(headers: &HeaderMap) -> u32 {
    if let Some(id) = headers.get("x-session-id").and_then(|v| v.to_str().ok()) {
        return session::derive_seed(id);
    }
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0)
}

fn parse_branch(s: &str) -> Option<Branch> {
    match s {
        "orgueil" => Some(Branch::Orgueil),
        "amour" => Some(Branch::Amour),
        "doute" => Some(Branch::Doute),
        "peur" => Some(Branch::Peur),
        "mefiance" | "méfiance" => Some(Branch::Mefiance),
        _ => None,
    }
}

// ── Classification — binaire (oui/non) ───────────────────────────────────────

fn classify_binary_keywords(transcript: &str) -> BinaryAnswer {
    let lower = transcript.to_lowercase();

    const POSITIVE: &[&str] = &[
        "oui",
        "ouais",
        "yes",
        "yeah",
        "ok",
        "okay",
        "d'accord",
        "daccord",
        "vas-y",
        "vasy",
        "allez",
        "bien sur",
        "biensur",
        "evidemment",
        "évidemment",
        "absolument",
        "carrement",
        "carrément",
        "volontiers",
        "allons-y",
    ];
    const NEGATIVE: &[&str] = &[
        "non",
        "nope",
        "jamais",
        "pas question",
        "surtout pas",
        "hors de question",
        "impossible",
        "refuse",
        "refus",
        "je refuse",
        "certainement pas",
        "absolument pas",
        "en aucun cas",
        "no",
    ];

    let pos: usize = POSITIVE.iter().filter(|kw| lower.contains(**kw)).count();
    let neg: usize = NEGATIVE.iter().filter(|kw| lower.contains(**kw)).count();

    // Règle : positif strict (pos > neg) → Yes ; négatif au moins égal (neg >= pos) → No ; aucun match → Ambiguous
    if pos >= 1 && pos > neg {
        BinaryAnswer::Yes
    } else if neg >= 1 && neg >= pos {
        BinaryAnswer::No
    } else {
        BinaryAnswer::Ambiguous
    }
}

async fn claude_classify_binary(transcript: &str) -> anyhow::Result<BinaryAnswer> {
    let api_key = std::env::var("ANTHROPIC_API_KEY")?;
    let base = std::env::var("ANTHROPIC_API_BASE")
        .unwrap_or_else(|_| "https://api.anthropic.com".to_string());
    let client = reqwest::Client::new();

    let body = serde_json::json!({
        "model": "claude-haiku-4-5-20251001",
        "max_tokens": 5,
        "temperature": 0.1,
        "messages": [{"role": "user", "content":
            format!("L'utilisateur a dit : \"{transcript}\". Réponds uniquement par 'oui' ou 'non'.")
        }]
    });

    let resp = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        client
            .post(format!("{base}/v1/messages"))
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send(),
    )
    .await??;

    let json: serde_json::Value = resp.json().await?;
    let text = json["content"][0]["text"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_lowercase();

    Ok(match text.as_str() {
        "oui" | "yes" => BinaryAnswer::Yes,
        "non" | "no" => BinaryAnswer::No,
        _ => BinaryAnswer::Ambiguous,
    })
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_wave(freq: f32, sample_rate: usize, duration_secs: f32) -> Vec<f32> {
        use std::f32::consts::PI;
        let n = (sample_rate as f32 * duration_secs) as usize;
        (0..n)
            .map(|i| (2.0 * PI * freq * i as f32 / sample_rate as f32).sin())
            .collect()
    }

    #[test]
    fn test_pitch_to_gender_male_100hz() {
        let s = sine_wave(100.0, PITCH_SAMPLE_RATE, 2.0);
        assert!(matches!(pitch_to_gender(&s), Gender::Male));
    }

    #[test]
    fn test_pitch_to_gender_female_220hz() {
        let s = sine_wave(220.0, PITCH_SAMPLE_RATE, 2.0);
        assert!(matches!(pitch_to_gender(&s), Gender::Female));
    }

    #[test]
    fn test_pitch_to_gender_ambiguous_165hz() {
        let s = sine_wave(165.0, PITCH_SAMPLE_RATE, 2.0);
        assert!(matches!(pitch_to_gender(&s), Gender::Unknown));
    }

    #[test]
    fn test_pitch_to_gender_silence_unknown() {
        let s = vec![0.0f32; PITCH_SAMPLE_RATE * 2];
        assert!(matches!(pitch_to_gender(&s), Gender::Unknown));
    }

    #[test]
    fn test_pitch_to_gender_empty_unknown() {
        assert!(matches!(pitch_to_gender(&[]), Gender::Unknown));
    }

    #[test]
    fn test_pitch_to_gender_too_short_unknown() {
        let s = vec![0.5f32; PITCH_SIZE - 1];
        assert!(matches!(pitch_to_gender(&s), Gender::Unknown));
    }

    #[test]
    fn test_parse_branch_known_values() {
        assert!(matches!(parse_branch("orgueil"), Some(Branch::Orgueil)));
        assert!(matches!(parse_branch("amour"), Some(Branch::Amour)));
        assert!(matches!(parse_branch("doute"), Some(Branch::Doute)));
        assert!(matches!(parse_branch("peur"), Some(Branch::Peur)));
        assert!(matches!(parse_branch("mefiance"), Some(Branch::Mefiance)));
    }

    #[test]
    fn test_parse_branch_unknown_returns_none() {
        assert!(parse_branch("colère").is_none());
        assert!(parse_branch("").is_none());
    }

    #[test]
    fn test_classify_keywords_orgueil() {
        let branch = classify_keywords("moi je mérite mieux que ça, j'ai réussi");
        assert!(matches!(branch, Branch::Orgueil));
    }

    #[test]
    fn test_classify_keywords_empty_returns_doute() {
        let branch = classify_keywords("");
        assert!(matches!(branch, Branch::Doute));
    }

    #[test]
    fn test_classify_binary_yes_oui() {
        assert!(matches!(
            classify_binary_keywords("oui bien sûr"),
            BinaryAnswer::Yes
        ));
    }

    #[test]
    fn test_classify_binary_yes_daccord() {
        assert!(matches!(
            classify_binary_keywords("d'accord vas-y"),
            BinaryAnswer::Yes
        ));
    }

    #[test]
    fn test_classify_binary_no_jamais() {
        assert!(matches!(
            classify_binary_keywords("non jamais"),
            BinaryAnswer::No
        ));
    }

    #[test]
    fn test_classify_binary_no_pas_question() {
        assert!(matches!(
            classify_binary_keywords("pas question surtout pas"),
            BinaryAnswer::No
        ));
    }

    #[test]
    fn test_classify_binary_ambiguous_empty() {
        assert!(matches!(
            classify_binary_keywords(""),
            BinaryAnswer::Ambiguous
        ));
    }

    #[test]
    fn test_classify_binary_conflict_returns_no() {
        // neg_count (1) >= pos_count (1) → No (cf. schéma)
        assert!(matches!(
            classify_binary_keywords("oui non"),
            BinaryAnswer::No
        ));
    }

    #[test]
    fn test_classify_binary_ambiguous_no_keyword() {
        assert!(matches!(
            classify_binary_keywords("je suis là maintenant"),
            BinaryAnswer::Ambiguous
        ));
    }

    #[test]
    fn test_classify_keywords_mefiance_refus_conditionnel() {
        let branch = classify_keywords("je ne le voudrais pas comme ça");
        assert!(matches!(branch, Branch::Mefiance));
    }

    #[test]
    fn test_classify_keywords_mefiance_echange() {
        let branch = classify_keywords("qu'est-ce que tu veux en échange");
        assert!(matches!(branch, Branch::Mefiance));
    }

    #[test]
    fn test_classify_keywords_doute_conditionnel() {
        let branch = classify_keywords("je ne sais pas si c'est ce que je veux");
        assert!(matches!(branch, Branch::Doute));
    }

    #[test]
    fn test_classify_keywords_peur_remplacement() {
        let branch = classify_keywords("j'ai peur d'être remplacé par l'IA");
        assert!(matches!(branch, Branch::Peur));
    }

    #[test]
    fn test_classify_keywords_peur_obsolete() {
        let branch = classify_keywords("je ne veux pas devenir obsolète");
        assert!(matches!(branch, Branch::Peur));
    }

    #[test]
    fn test_classify_keywords_peur_surveillance() {
        let branch = classify_keywords("je ne veux pas être surveillé en permanence");
        assert!(matches!(branch, Branch::Peur));
    }

    #[test]
    fn test_classify_keywords_peur_trop_puissant() {
        let branch =
            classify_keywords("si elle devient trop puissante on ne pourra plus rien faire");
        assert!(matches!(branch, Branch::Peur));
    }

    #[test]
    fn test_classify_keywords_peur_garder_emploi() {
        let branch = classify_keywords("j'espère juste garder mon emploi");
        assert!(matches!(branch, Branch::Peur));
    }
}
