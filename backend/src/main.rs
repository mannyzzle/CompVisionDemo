// main.rs — Entry point for the CompVision backend server
//
// This file sets up:
// 1. Structured logging (tracing) so we can see what the server is doing
// 2. An Axum router with routes for health checks and WebSocket
// 3. CORS middleware so the React frontend can talk to us
// 4. A TCP listener on port 3001

// `mod` declarations tell Rust "look for these modules in separate files"
mod errors;
mod routes;

use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

// #[tokio::main] transforms this into an async entry point.
// Under the hood it creates a Tokio runtime and blocks on this function.
#[tokio::main]
async fn main() {
    // Initialize the tracing subscriber for structured logging.
    // This reads the RUST_LOG env var to control log levels.
    // Default to "info" level if RUST_LOG is not set.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "comp_vision_backend=info,tower_http=info".into()),
        )
        .init();

    // Build CORS layer — allows the React dev server (localhost:5173)
    // to make requests to this backend (localhost:3001).
    // In production you'd restrict this to specific origins.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build the application router by merging route groups.
    // `merge()` combines multiple routers into one — keeps routes organized.
    let app = Router::new()
        .merge(routes::health::router())
        .merge(routes::ws::router())
        .layer(cors); // .layer() wraps ALL routes with middleware

    // Bind to port 3001 on all interfaces (0.0.0.0).
    // `TcpListener::bind` is async — it returns a Future we must .await
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001")
        .await
        .expect("Failed to bind to port 3001");

    info!("🚀 Backend listening on http://localhost:3001");

    // `axum::serve` runs the server until the process is killed.
    // This is a long-running future — it never resolves under normal operation.
    axum::serve(listener, app)
        .await
        .expect("Server error");
}
