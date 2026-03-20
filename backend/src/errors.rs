// errors.rs — Centralized error handling for the backend
//
// In Rust, we don't use exceptions. Instead, we define error types
// and return Result<T, E> from functions that can fail.
// Axum needs errors to implement IntoResponse so it can send them as HTTP responses.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use tracing::error;

/// AppError wraps all possible errors in our application.
/// As we add features (database, file I/O, etc.), we'll add variants here.
///
/// `#[derive(Debug)]` auto-generates debug formatting — required for error types.
#[derive(Debug)]
pub enum AppError {
    /// A generic internal error with a message
    Internal(String),
    /// An error from the OpenCV library (camera, image processing, etc.)
    OpenCv(String),
}

// `impl IntoResponse` tells Axum how to convert our error into an HTTP response.
// This is a Rust "trait implementation" — similar to implementing an interface in other languages.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // `match` is Rust's pattern matching — like a switch statement but more powerful.
        // It forces you to handle every variant (exhaustive matching).
        let (status, message) = match self {
            AppError::Internal(msg) => {
                // Log the error server-side for debugging
                error!("Internal error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
            AppError::OpenCv(msg) => {
                error!("OpenCV error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
        };

        // Return a tuple of (StatusCode, String) — Axum converts this to a response
        (status, message).into_response()
    }
}

// `impl From<T>` lets us use the `?` operator to automatically convert errors.
// When a function returns Result<_, AppError>, any String error can be converted
// automatically with `some_fallible_call().map_err(|e| e.to_string())?`
impl From<String> for AppError {
    fn from(msg: String) -> Self {
        AppError::Internal(msg)
    }
}

// Convert OpenCV errors automatically when using the `?` operator.
// Example: `opencv::videoio::VideoCapture::new(0, CAP_ANY)?` in a function
// returning Result<_, AppError> will auto-convert opencv::Error to AppError::OpenCv.
impl From<opencv::Error> for AppError {
    fn from(err: opencv::Error) -> Self {
        AppError::OpenCv(format!("{}", err))
    }
}
