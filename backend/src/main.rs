//! Backend Axum pour L'OFFRE — endpoints /api/classify, /api/classify_binary, /api/session

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod classify;
mod mode;
mod session;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "loffre_api=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let mode = mode::AppMode::from_env();
    tracing::info!("Starting in mode: {:?}", mode);

    let app = Router::new()
        .route("/api/session", get(session::session_handler))
        .route("/api/classify", post(classify::classify_handler))
        .route(
            "/api/classify_binary",
            post(classify::classify_binary_handler),
        )
        .layer(CorsLayer::permissive())
        .with_state(mode);

    let addr = "0.0.0.0:3000";
    tracing::info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
