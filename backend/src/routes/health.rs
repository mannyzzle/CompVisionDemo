// routes/health.rs — Health check endpoint
//
// A health check endpoint is standard practice for any backend service.
// Load balancers, orchestrators (K8s), and monitoring tools hit this
// to verify the service is alive and responding.

use axum::{routing::get, Json, Router};
use serde::Serialize;

use crate::AppState;

/// The response body for the health check endpoint.
/// `#[derive(Serialize)]` auto-generates JSON serialization code.
/// Axum's `Json<T>` wrapper will call this to produce the response body.
#[derive(Serialize)]
pub struct HealthResponse {
    status: String,
    service: String,
}

/// Creates a Router with the health check route.
/// This function is called from main.rs and merged into the main router.
/// Returns Router<AppState> to be compatible with the stateful WebSocket router,
/// even though this handler doesn't use the state.
pub fn router() -> Router<AppState> {
    Router::new().route("/health", get(health_check))
}

/// Handler for GET /health
///
/// `Json(...)` wraps the struct in a JSON response with Content-Type: application/json.
/// Axum automatically sets the 200 OK status code when we return Json directly.
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "comp-vision-backend".to_string(),
    })
}
