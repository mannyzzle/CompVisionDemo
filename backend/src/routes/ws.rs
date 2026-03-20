// routes/ws.rs — WebSocket echo endpoint
//
// WebSockets provide full-duplex communication over a single TCP connection.
// Unlike HTTP (request→response), both sides can send messages at any time.
// This is perfect for real-time telemetry: the backend pushes data to the frontend
// without the frontend having to poll.
//
// For Phase 1, this is a simple "echo" server — it sends back whatever it receives.
// In Phase 2, we'll replace this with a telemetry data stream.

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
    routing::get,
    Router,
};
use futures::{SinkExt, StreamExt};
use tracing::{info, warn};

/// Creates a Router with the WebSocket route.
pub fn router() -> Router {
    Router::new().route("/ws", get(ws_handler))
}

/// HTTP handler that upgrades the connection to WebSocket.
///
/// `WebSocketUpgrade` is an Axum extractor — it reads the incoming request
/// and prepares the protocol upgrade. The `.on_upgrade()` callback runs
/// once the upgrade handshake completes.
async fn ws_handler(ws: WebSocketUpgrade) -> Response {
    info!("New WebSocket connection request");
    // `on_upgrade` takes a closure that receives the established WebSocket.
    // `handle_socket` is an async function that manages the connection's lifetime.
    ws.on_upgrade(handle_socket)
}

/// Manages a single WebSocket connection.
///
/// `socket.split()` gives us separate send/receive halves — this is a common
/// pattern in Rust async I/O to avoid borrow conflicts. You can send and
/// receive concurrently without a mutex.
async fn handle_socket(socket: WebSocket) {
    // Split the socket into a sender and receiver.
    // `sender` implements `Sink` (for sending) and `receiver` implements `Stream` (for receiving).
    let (mut sender, mut receiver) = socket.split();

    info!("WebSocket connection established");

    // `.next()` pulls the next message from the stream.
    // `while let Some(...)` loops until the stream ends (client disconnects).
    // The `Ok(msg)` pattern filters out transport errors automatically.
    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            // Text message — echo it back
            Message::Text(text) => {
                info!("Received: {}", text);
                if sender.send(Message::Text(text)).await.is_err() {
                    // If send fails, the client disconnected — break out of the loop
                    break;
                }
            }
            // Close message — the client wants to disconnect gracefully
            Message::Close(_) => {
                info!("Client sent close frame");
                break;
            }
            // Ping/Pong — handled automatically by Axum, but we match them
            // to be explicit. `_` catches Binary and other message types.
            _ => {}
        }
    }

    warn!("WebSocket connection closed");
}
