//! Bouchon de l'API Anthropic Messages (`POST /v1/messages`).
//!
//! Le backend appelle cette route pour deux usages distingués par le contenu du prompt :
//! la classification en branche (question ouverte) et la classification binaire oui/non.
//! La réponse mise en file (`branch_queue` / `binary_queue`) est prioritaire ; à défaut,
//! un mini classifieur par mots-clés s'applique sur le transcript extrait du prompt.

use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::{latency, SharedState};

/// Renvoie une réponse au format Anthropic après une latence aléatoire réaliste.
pub async fn messages_handler(
    State(state): State<SharedState>,
    Json(body): Json<Value>,
) -> Json<Value> {
    let prompt = body["messages"][0]["content"].as_str().unwrap_or("");
    let binary = is_binary_prompt(prompt);

    let (word, delay) = {
        let mut s = state.lock().expect("stub state mutex poisoned");
        let word = if binary {
            s.binary_queue
                .pop_front()
                .unwrap_or_else(|| mini_classify_binary(prompt).to_string())
        } else {
            s.branch_queue
                .pop_front()
                .unwrap_or_else(|| mini_classify_branch(prompt).to_string())
        };
        (word, s.claude_delay)
    };

    latency::sleep_in(delay).await;
    tracing::info!(%word, binary, "claude stub → réponse");

    Json(json!({
        "id": "msg_stub",
        "type": "message",
        "role": "assistant",
        "model": "claude-haiku-stub",
        "content": [{ "type": "text", "text": word }],
        "stop_reason": "end_turn",
        "usage": { "input_tokens": 0, "output_tokens": 0 },
    }))
}

/// Détecte le prompt de classification binaire (qui se termine par la consigne oui/non).
fn is_binary_prompt(prompt: &str) -> bool {
    prompt.contains("'oui' ou 'non'")
}

/// Extrait le transcript du prompt selon son type.
///
/// - Question ouverte : tout ce qui suit `"Texte : "`.
/// - Binaire : le texte entre les guillemets de `L'utilisateur a dit : "..."`.
fn extract_transcript(prompt: &str) -> &str {
    if let Some(rest) = prompt.split_once("Texte : ") {
        return rest.1.trim();
    }
    if let Some(start) = prompt.find('"') {
        let after = &prompt[start + 1..];
        if let Some(end) = after.find('"') {
            return after[..end].trim();
        }
    }
    prompt.trim()
}

/// Mini classifieur en branche par mots-clés. Défaut : `doute`.
fn mini_classify_branch(prompt: &str) -> &'static str {
    let text = extract_transcript(prompt).to_lowercase();

    // (branche, mots-clés) — ordre = priorité en cas d'égalité de score.
    let table: &[(&str, &[&str])] = &[
        (
            "peur",
            &[
                "peur", "remplac", "obsolèt", "obsolet", "broyé", "dépass", "surveil",
            ],
        ),
        (
            "mefiance",
            &[
                "méfie",
                "mefie",
                "devrait pas",
                "arrêt",
                "arret",
                "exister",
                "refuse",
                "danger",
            ],
        ),
        (
            "amour",
            &[
                "proche", "famille", "aider", "autres", "ensemble", "aimer", "enfant",
            ],
        ),
        (
            "orgueil",
            &[
                "élev", "elev", "accompl", "grand", "réuss", "puissan", "meilleur",
            ],
        ),
    ];

    let mut best: (&str, usize) = ("doute", 0);
    for (branch, keywords) in table {
        let score = keywords.iter().filter(|k| text.contains(**k)).count();
        if score > best.1 {
            best = (branch, score);
        }
    }
    best.0
}

/// Mini classifieur binaire par mots-clés. Défaut : `ambigu` (mappé en `Ambiguous`).
fn mini_classify_binary(prompt: &str) -> &'static str {
    let text = extract_transcript(prompt).to_lowercase();

    let no = ["non", "jamais", "arrête", "arrete", "stop", "surtout pas"];
    let yes = [
        "oui",
        "ouais",
        "carrément",
        "carrement",
        "bien sûr",
        "d'accord",
    ];

    if no.iter().any(|k| text.contains(k)) {
        "non"
    } else if yes.iter().any(|k| text.contains(k)) {
        "oui"
    } else {
        "ambigu"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_prompt(transcript: &str) -> String {
        format!("Classifie ce texte ...\n\nTexte : {transcript}")
    }

    fn binary_prompt(transcript: &str) -> String {
        format!("L'utilisateur a dit : \"{transcript}\". Réponds uniquement par 'oui' ou 'non'.")
    }

    #[test]
    fn test_is_binary_prompt() {
        assert!(is_binary_prompt(&binary_prompt("peu importe")));
        assert!(!is_binary_prompt(&open_prompt("peu importe")));
    }

    #[test]
    fn test_extract_transcript_open() {
        assert_eq!(extract_transcript(&open_prompt("j'ai peur")), "j'ai peur");
    }

    #[test]
    fn test_extract_transcript_binary() {
        assert_eq!(
            extract_transcript(&binary_prompt("oui carrément")),
            "oui carrément"
        );
    }

    #[test]
    fn test_mini_classify_branch_peur() {
        assert_eq!(
            mini_classify_branch(&open_prompt("j'ai peur d'être remplacé")),
            "peur"
        );
    }

    #[test]
    fn test_mini_classify_branch_mefiance() {
        assert_eq!(
            mini_classify_branch(&open_prompt("ça ne devrait pas exister, je m'en méfie")),
            "mefiance"
        );
    }

    #[test]
    fn test_mini_classify_branch_defaults_to_doute() {
        assert_eq!(
            mini_classify_branch(&open_prompt("je sais pas trop peut-être")),
            "doute"
        );
    }

    #[test]
    fn test_mini_classify_binary_no() {
        assert_eq!(mini_classify_binary(&binary_prompt("non jamais")), "non");
    }

    #[test]
    fn test_mini_classify_binary_yes() {
        assert_eq!(mini_classify_binary(&binary_prompt("oui d'accord")), "oui");
    }

    #[test]
    fn test_mini_classify_binary_ambiguous() {
        assert_eq!(mini_classify_binary(&binary_prompt("hmm bof")), "ambigu");
    }
}
