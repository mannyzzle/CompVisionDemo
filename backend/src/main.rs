// main.rs — Entry point for the CompVision backend server
//
// This file sets up:
// 1. Structured logging (tracing) so we can see what the server is doing
// 2. A broadcast channel for streaming camera data to WebSocket clients
// 3. A camera capture thread (runs OpenCV on a dedicated OS thread)
// 4. An Axum router with routes for health checks and WebSocket telemetry
// 5. CORS middleware so the React frontend can talk to us
// 6. A TCP listener on port 3001

// `mod` declarations tell Rust "look for these modules in separate files"
mod errors;
mod routes;
mod vision;

use std::sync::Arc;

use axum::Router;
use tokio::sync::broadcast;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

/// Application state shared across all request handlers.
///
/// `Arc` (Atomic Reference Count) is Rust's thread-safe smart pointer.
/// It lets multiple WebSocket handlers share access to the broadcast sender
/// without copying it. When the last Arc is dropped, the inner value is freed.
///
/// The broadcast::Sender is the "write" end of the channel. Each WebSocket
/// handler calls `.subscribe()` on it to get a Receiver for that client.
pub type AppState = Arc<broadcast::Sender<String>>;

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

    // Create a broadcast channel for streaming tracking data.
    //
    // Capacity 16 means the channel holds up to 16 unsent messages per subscriber.
    // If a WebSocket client falls behind by more than 16 frames, it will skip
    // (receive a RecvError::Lagged) rather than blocking the camera thread.
    // This is intentional — for a dashboard, showing the latest data is more
    // important than showing every frame.
    let (tx, _rx) = broadcast::channel::<String>(16);
    let state: AppState = Arc::new(tx.clone());

    // Start the camera capture loop on a dedicated OS thread.
    // This runs independently of the Tokio async runtime.
    // It captures frames, runs tracking, and broadcasts results via `tx`.
    vision::capture::start_capture_loop(tx);

    // Build CORS layer — allows the React dev server (localhost:5173)
    // to make requests to this backend (localhost:3001).
    // In production you'd restrict this to specific origins.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build the application router.
    // Health check is stateless — it doesn't need access to the broadcast channel.
    // WebSocket route needs state to subscribe to the broadcast.
    let app = Router::new()
        .merge(routes::health::router())
        .merge(routes::ws::router())
        .with_state(state)
        .layer(cors);

    // Bind to port 3001 on all interfaces (0.0.0.0).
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
