//! Handler GET /api/session — génère un identifiant de session et une seed reproductible.

use axum::Json;
use serde::Serialize;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use tracing::info;

#[derive(Serialize)]
pub struct SessionResponse {
    pub session_id: String,
    pub seed: u32,
}

/// Génère une seed u32 déterministe à partir d'un session_id.
pub fn derive_seed(session_id: &str) -> u32 {
    let mut h = DefaultHasher::new();
    session_id.hash(&mut h);
    (h.finish() & 0xFFFF_FFFF) as u32
}

pub async fn session_handler() -> Json<SessionResponse> {
    let session_id = generate_session_id();
    let seed = derive_seed(&session_id);
    info!(session_id = %session_id, seed = seed, "new session");
    Json(SessionResponse { session_id, seed })
}

fn generate_session_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}
