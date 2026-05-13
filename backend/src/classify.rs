//! Handler POST /api/classify — reçoit un blob audio, retourne { branch, gender }.

use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::Json,
};
use serde::Serialize;

use crate::mode::AppMode;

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
#[allow(dead_code)] // Male and Female unused until F0 detection is implemented
pub enum Gender {
    Male,
    Female,
    Unknown,
}

pub async fn classify_handler(
    State(mode): State<AppMode>,
    mut multipart: Multipart,
) -> Result<Json<ClassifyResponse>, StatusCode> {
    let mut audio_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
        if field.name() == Some("audio") {
            audio_bytes = Some(field.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?.to_vec());
        }
    }

    let audio = audio_bytes.ok_or(StatusCode::BAD_REQUEST)?;

    let gender = detect_gender(&audio);

    let branch = match mode {
        AppMode::Public => classify_public(&audio).await.unwrap_or(Branch::Doute),
        AppMode::FallbackLow => {
            let transcript = whisper_api(&audio).await.unwrap_or_default();
            classify_keywords(&transcript)
        }
        AppMode::FallbackZero | AppMode::Offline => classify_offline(),
    };

    Ok(Json(ClassifyResponse { branch, gender }))
}

fn detect_gender(audio: &[u8]) -> Gender {
    // TODO: median F0 detection on first 2-3s via pitch-detection crate
    // Threshold: ~165 Hz, ambiguous zone 150-180 Hz → Unknown (conservative)
    let _ = audio;
    Gender::Unknown
}

async fn classify_public(audio: &[u8]) -> anyhow::Result<Branch> {
    let transcript = whisper_api(audio).await?;
    claude_classify(&transcript).await
}

async fn whisper_api(audio: &[u8]) -> anyhow::Result<String> {
    let api_key = std::env::var("OPENAI_API_KEY")?;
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
            .post("https://api.openai.com/v1/audio/transcriptions")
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
    let client = reqwest::Client::new();

    let prompt = format!(
        "Classifie ce texte en UN SEUL registre parmi : orgueil, amour, doute, peur, mefiance.\n\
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
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send(),
    )
    .await??;

    let json: serde_json::Value = resp.json().await?;
    let text = json["content"][0]["text"].as_str().unwrap_or("").trim().to_lowercase();

    parse_branch(&text).ok_or_else(|| anyhow::anyhow!("unknown branch: {text}"))
}

fn classify_keywords(transcript: &str) -> Branch {
    let text = transcript.to_lowercase();

    let scores = [
        (Branch::Orgueil,  ["je", "moi", "mien", "mérite", "supérieur", "réussi", "accompli"].as_slice()),
        (Branch::Amour,    ["amour", "aime", "eux", "elle", "lui", "ensemble", "coeur", "tendresse"].as_slice()),
        (Branch::Doute,    ["doute", "peut-être", "sais pas", "incertain", "hésit", "pas sûr"].as_slice()),
        (Branch::Peur,     ["peur", "effrayé", "inquiet", "angoisse", "terrifié", "crainte"].as_slice()),
        (Branch::Mefiance, ["ment", "manipule", "méfie", "cache", "trahis", "suspect"].as_slice()),
    ];

    let (branch, score) = scores
        .iter()
        .map(|(b, keywords)| {
            let count = keywords.iter().filter(|kw| text.contains(**kw)).count();
            (*b, count)
        })
        .max_by_key(|(_, s)| *s)
        .unwrap_or((Branch::Doute, 0));

    if score == 0 { Branch::Doute } else { branch }
}

fn classify_offline() -> Branch {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);

    // Weighted random: Doute (30%), Orgueil (25%), Amour (20%), Peur (15%), Méfiance (10%)
    match seed % 100 {
        0..=29  => Branch::Doute,
        30..=54 => Branch::Orgueil,
        55..=74 => Branch::Amour,
        75..=89 => Branch::Peur,
        _       => Branch::Mefiance,
    }
}

fn parse_branch(s: &str) -> Option<Branch> {
    match s {
        "orgueil"  => Some(Branch::Orgueil),
        "amour"    => Some(Branch::Amour),
        "doute"    => Some(Branch::Doute),
        "peur"     => Some(Branch::Peur),
        "mefiance" | "méfiance" => Some(Branch::Mefiance),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
