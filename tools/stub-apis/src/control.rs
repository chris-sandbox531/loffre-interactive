//! Endpoints de contrôle `/__control` : scripter les réponses des cas de test.
//!
//! Ces routes ne font pas partie des API imitées ; elles permettent à un test ou à un
//! opérateur de mettre en file la prochaine réponse de chaque service avant de lancer
//! une session.

use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::SharedState;

/// Corps de `POST /__control/next`. Chaque champ fourni est poussé dans sa file.
#[derive(Debug, Deserialize)]
pub struct NextRequest {
    /// Prochain transcript renvoyé par le bouchon Whisper.
    pub transcript: Option<String>,
    /// Prochaine branche renvoyée par le bouchon Claude (question ouverte).
    pub branch: Option<String>,
    /// Prochaine réponse oui/non/ambiguous renvoyée par le bouchon Claude (binaire).
    pub binary: Option<String>,
}

/// Vue de l'état des files, renvoyée par `GET /__control/state`.
#[derive(Debug, Serialize)]
pub struct StateView {
    pub whisper_queue: Vec<String>,
    pub branch_queue: Vec<String>,
    pub binary_queue: Vec<String>,
    pub whisper_delay_ms: (u64, u64),
    pub claude_delay_ms: (u64, u64),
}

/// Met en file la prochaine réponse de chaque service fourni.
pub async fn next_handler(
    State(state): State<SharedState>,
    Json(req): Json<NextRequest>,
) -> Json<Value> {
    let mut s = state.lock().expect("stub state mutex poisoned");
    if let Some(t) = req.transcript {
        s.whisper_queue.push_back(t);
    }
    if let Some(b) = req.branch {
        s.branch_queue.push_back(b.trim().to_lowercase());
    }
    if let Some(b) = req.binary {
        s.binary_queue.push_back(b.trim().to_lowercase());
    }
    Json(json!({
        "ok": true,
        "whisper_queue_len": s.whisper_queue.len(),
        "branch_queue_len": s.branch_queue.len(),
        "binary_queue_len": s.binary_queue.len(),
    }))
}

/// Vide les trois files.
pub async fn reset_handler(State(state): State<SharedState>) -> Json<Value> {
    let mut s = state.lock().expect("stub state mutex poisoned");
    s.whisper_queue.clear();
    s.branch_queue.clear();
    s.binary_queue.clear();
    Json(json!({ "ok": true }))
}

/// Renvoie le contenu courant des files (debug).
pub async fn state_handler(State(state): State<SharedState>) -> Json<StateView> {
    let s = state.lock().expect("stub state mutex poisoned");
    Json(StateView {
        whisper_queue: s.whisper_queue.iter().cloned().collect(),
        branch_queue: s.branch_queue.iter().cloned().collect(),
        binary_queue: s.binary_queue.iter().cloned().collect(),
        whisper_delay_ms: s.whisper_delay,
        claude_delay_ms: s.claude_delay,
    })
}
