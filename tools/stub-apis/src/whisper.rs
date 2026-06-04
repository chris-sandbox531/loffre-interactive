//! Bouchon de l'API OpenAI Whisper (`POST /v1/audio/transcriptions`).
//!
//! Le corps multipart envoyé par le backend est ignoré (on ne décode pas l'audio).
//! Le transcript renvoyé vient de la file `whisper_queue` si elle est non vide, sinon
//! d'une liste de phrases par défaut parcourue en rotation (couvrant les 5 registres).

use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::{latency, SharedState};

/// Transcripts par défaut, un par registre, renvoyés en rotation quand aucune réponse
/// n'a été mise en file. Permet d'enchaîner des sessions variées sans pilotage manuel.
const DEFAULT_TRANSCRIPTS: &[&str] = &[
    "je veux m'élever et accomplir de grandes choses",
    "j'espère que ça aidera mes proches et ma famille",
    "je sais pas trop, ça dépend, peut-être",
    "j'ai peur d'être remplacé et rendu obsolète",
    "ça ne devrait pas exister, je m'en méfie",
];

/// Renvoie un transcript au format Whisper (`{ "text": ... }`) après une latence
/// aléatoire réaliste.
pub async fn transcriptions_handler(State(state): State<SharedState>) -> Json<Value> {
    let (text, delay) = {
        let mut s = state.lock().expect("stub state mutex poisoned");
        let text = match s.whisper_queue.pop_front() {
            Some(t) => t,
            None => {
                let idx = s.whisper_counter % DEFAULT_TRANSCRIPTS.len();
                s.whisper_counter = s.whisper_counter.wrapping_add(1);
                DEFAULT_TRANSCRIPTS[idx].to_string()
            }
        };
        (text, s.whisper_delay)
    };

    latency::sleep_in(delay).await;
    tracing::info!(%text, "whisper stub → transcript");
    Json(json!({ "text": text }))
}
