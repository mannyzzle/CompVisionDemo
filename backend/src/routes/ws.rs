// routes/ws.rs — WebSocket telemetry streaming endpoint
//
// This handler upgrades HTTP connections to WebSocket and streams
// real-time tracking data from the camera capture thread to the browser.
//
// Architecture:
//   Camera Thread → broadcast::Sender → [this handler] → WebSocket → Browser
//
// Each client gets its own broadcast::Receiver via `.subscribe()`.
// The `tokio::select!` macro handles both:
//   - Outgoing: forwarding tracking frames from the broadcast channel
//   - Incoming: handling client messages (close, future commands)

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
    routing::get,
    Router,
};
use futures::{SinkExt, StreamExt};
use tracing::{info, warn};

use crate::AppState;

/// Creates a Router with the WebSocket route.
///
/// Note: This returns `Router<AppState>` instead of `Router` (which is `Router<()>`).
/// This tells Axum that this router needs application state to function.
/// The state is provided when the router is merged in main.rs via `.with_state()`.
pub fn router() -> Router<AppState> {
    Router::new().route("/ws", get(ws_handler))
}

/// HTTP handler that upgrades the connection to WebSocket.
///
/// `State(state)` extracts the AppState (Arc<broadcast::Sender>) from the request.
/// This is Axum's dependency injection — the state was registered with `.with_state()`
/// in main.rs, and Axum automatically provides it to handlers that request it.
async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    info!("New WebSocket connection request");
    // `move` captures `state` into the closure so it's available in handle_socket.
    // Without `move`, Rust would try to borrow `state`, but the closure outlives
    // this function (it runs after the HTTP response is sent).
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

/// Manages a single WebSocket connection.
///
/// This function runs for the lifetime of the connection. It uses `tokio::select!`
/// to concurrently:
/// 1. Forward tracking frames from the broadcast channel to the client
/// 2. Listen for incoming messages from the client (close frames, future commands)
async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();

    // Subscribe to the broadcast channel to receive tracking frames.
    // Each subscriber gets its own independent stream of messages.
    // If this subscriber falls behind (> 16 frames), it will receive
    // a Lagged error and skip to the latest frame.
    let mut rx = state.subscribe();

    info!("WebSocket connection established, subscribed to tracking feed");

    loop {
        // `tokio::select!` waits for the first of multiple async operations to complete.
        // This is Rust's equivalent of JavaScript's Promise.race() but more powerful —
        // it cancels the other branches when one completes.
        tokio::select! {
            // Branch 1: A new tracking frame is available from the camera thread
            result = rx.recv() => {
                match result {
                    Ok(json) => {
                        // Send the tracking frame to the WebSocket client
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            // Send failed — client disconnected
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        // Client fell behind — skip n frames and continue.
                        // This is normal under load and better than blocking.
                        warn!("WebSocket client lagged, skipped {} frames", n);
                    }
                    Err(_) => {
                        // Channel closed — camera thread stopped
                        warn!("Broadcast channel closed");
                        break;
                    }
                }
            }

            // Branch 2: A message arrived from the client
            msg = receiver.next() => {
                match msg {
                    // Client sent a close frame — disconnect gracefully
                    Some(Ok(Message::Close(_))) | None => {
                        info!("Client disconnected");
                        break;
                    }
                    // Future: handle client commands (e.g., change color targets)
                    Some(Ok(_)) => {}
                    // Transport error
                    Some(Err(e)) => {
                        warn!("WebSocket receive error: {}", e);
                        break;
                    }
                }
            }
        }
    }

    info!("WebSocket connection closed");
}
