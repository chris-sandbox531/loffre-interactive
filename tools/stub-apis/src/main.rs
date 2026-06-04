//! Serveur-bouchon (stub) imitant les API OpenAI Whisper et Anthropic Messages.
//!
//! Objectif : tester la boucle complète de L'OFFRE (frontend → backend → Whisper →
//! Claude → branche) **sans consommer de tokens API**, avec une **latence aléatoire
//! réaliste** et la possibilité de **scripter des cas de test précis** via `/__control`.
//!
//! Le backend y est branché en pointant `OPENAI_API_BASE` et `ANTHROPIC_API_BASE` vers
//! ce serveur (voir `docker-compose.stub.yml`). Un seul binaire sert les deux API.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use axum::{
    routing::{get, post},
    Router,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod claude;
mod control;
mod latency;
mod whisper;

/// État partagé du bouchon : trois files indépendantes pilotées par `/__control`,
/// plus les plages de latence et un compteur pour les transcripts par défaut rotatifs.
#[derive(Debug)]
pub struct StubState {
    /// Transcripts à renvoyer par `/v1/audio/transcriptions` (FIFO).
    pub whisper_queue: VecDeque<String>,
    /// Branches à renvoyer par `/v1/messages` (question ouverte, FIFO).
    pub branch_queue: VecDeque<String>,
    /// Réponses oui/non/ambiguous à renvoyer par `/v1/messages` (binaire, FIFO).
    pub binary_queue: VecDeque<String>,
    /// Plage (min, max) de latence Whisper en millisecondes.
    pub whisper_delay: (u64, u64),
    /// Plage (min, max) de latence Claude en millisecondes.
    pub claude_delay: (u64, u64),
    /// Compteur pour faire tourner les transcripts par défaut.
    pub whisper_counter: usize,
}

/// État partagé, protégé par un `Mutex` (jamais tenu au travers d'un `await`).
pub type SharedState = Arc<Mutex<StubState>>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "stub_apis=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let whisper_delay = latency::parse_range(
        &std::env::var("WHISPER_DELAY_MS").unwrap_or_else(|_| "800-2500".to_string()),
    );
    let claude_delay = latency::parse_range(
        &std::env::var("CLAUDE_DELAY_MS").unwrap_or_else(|_| "400-1200".to_string()),
    );

    let state: SharedState = Arc::new(Mutex::new(StubState {
        whisper_queue: VecDeque::new(),
        branch_queue: VecDeque::new(),
        binary_queue: VecDeque::new(),
        whisper_delay,
        claude_delay,
        whisper_counter: 0,
    }));

    let app = Router::new()
        .route(
            "/v1/audio/transcriptions",
            post(whisper::transcriptions_handler),
        )
        .route("/v1/messages", post(claude::messages_handler))
        .route("/__control/next", post(control::next_handler))
        .route("/__control/reset", post(control::reset_handler))
        .route("/__control/state", get(control::state_handler))
        .with_state(state);

    let port = std::env::var("STUB_PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{port}");
    tracing::info!(
        "stub-apis listening on {addr} (whisper {:?} ms, claude {:?} ms)",
        whisper_delay,
        claude_delay
    );

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
