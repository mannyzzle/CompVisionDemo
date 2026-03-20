// vision/capture.rs — Camera capture loop
//
// This module runs the webcam capture on a dedicated OS thread (not a Tokio task).
// Why a separate thread? OpenCV's VideoCapture is blocking I/O — it waits for
// the camera hardware to deliver each frame. Blocking inside a Tokio task would
// stall the async runtime and prevent WebSocket messages from being sent.
//
// The capture loop communicates with the async world via a broadcast channel:
//
//   [Camera Thread] --broadcast::Sender--> [WebSocket Handler (Tokio)]
//
// Each connected WebSocket client subscribes to the broadcast and receives
// every frame independently. If a client is slow, old frames are dropped
// (bounded channel capacity).

use std::time::Duration;

use base64::Engine;
use opencv::core::{Mat, Vector};
use opencv::imgcodecs;
use opencv::prelude::*;
use opencv::videoio::{self, VideoCaptureTrait, VideoCaptureTraitConst};
use tokio::sync::broadcast;
use tracing::{error, info, warn};

use super::tracker::{default_targets, DualTracker};
use super::types::TrackingFrame;

/// JPEG compression quality (0-100). Lower = smaller files, more artifacts.
/// 50 is a good balance for a dashboard — clear enough to see, small enough
/// to send 15 times per second over WebSocket (~30-50KB per frame).
const JPEG_QUALITY: i32 = 50;

/// Target frame width in pixels
const FRAME_WIDTH: f64 = 640.0;

/// Target frame height in pixels
const FRAME_HEIGHT: f64 = 480.0;

/// How long to sleep between frames. 66ms ≈ 15 fps.
const FRAME_INTERVAL: Duration = Duration::from_millis(66);

/// Starts the camera capture loop on a dedicated OS thread.
///
/// This function returns immediately — the capture runs in the background.
/// Frames are broadcast as serialized JSON strings via the `tx` channel.
///
/// # Arguments
/// * `tx` - A broadcast sender. Each WebSocket client calls `tx.subscribe()`
///          to get its own receiver.
pub fn start_capture_loop(tx: broadcast::Sender<String>) {
    std::thread::spawn(move || {
        info!("Starting camera capture thread");

        // Open the default camera (index 0).
        // CAP_ANY tells OpenCV to auto-detect the backend (AVFoundation on macOS).
        let mut cam = match videoio::VideoCapture::new(0, videoio::CAP_ANY) {
            Ok(cam) => cam,
            Err(e) => {
                error!("Failed to open camera: {}. Is a webcam connected?", e);
                return;
            }
        };

        // Check if the camera actually opened (some systems return Ok but not opened)
        match cam.is_opened() {
            Ok(true) => info!("Camera opened successfully"),
            Ok(false) => {
                error!("Camera reported as not opened. Check camera permissions in System Settings.");
                return;
            }
            Err(e) => {
                error!("Failed to check camera status: {}", e);
                return;
            }
        }

        // Set resolution. The camera may not support exactly 640x480,
        // in which case it will use the closest supported resolution.
        let _ = cam.set(videoio::CAP_PROP_FRAME_WIDTH, FRAME_WIDTH);
        let _ = cam.set(videoio::CAP_PROP_FRAME_HEIGHT, FRAME_HEIGHT);

        // Create the tracker with default blue/green color targets
        let mut tracker = DualTracker::new(default_targets(), FRAME_WIDTH, FRAME_HEIGHT);

        // Reusable Mat buffer for camera frames.
        // In Rust, we allocate once and reuse to avoid per-frame allocation overhead.
        let mut frame = Mat::default();

        info!("Camera capture loop running at ~{} fps", 1000 / FRAME_INTERVAL.as_millis());

        loop {
            // Read a frame from the camera.
            // `read()` blocks until the camera hardware delivers the next frame.
            match cam.read(&mut frame) {
                Ok(true) if !frame.empty() => {
                    // Frame captured successfully — process it
                }
                Ok(_) => {
                    warn!("Empty frame from camera, retrying...");
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                Err(e) => {
                    warn!("Camera read error: {}, retrying...", e);
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
            }

            // Run the tracking pipeline on this frame
            let (objects, inter_tool_distance, collision_warning) = tracker.process_frame(&frame);

            // Encode the frame as JPEG for sending to the frontend.
            // We use a Vector<u8> (OpenCV's vector type) as the output buffer.
            let mut jpeg_buf: Vector<u8> = Vector::new();
            let encode_params = Vector::from_slice(&[imgcodecs::IMWRITE_JPEG_QUALITY, JPEG_QUALITY]);

            let frame_base64 = match imgcodecs::imencode(".jpg", &frame, &mut jpeg_buf, &encode_params) {
                Ok(true) => {
                    // Convert JPEG bytes to base64 string.
                    // Base64 encodes binary data as ASCII text, which can be
                    // safely transmitted in a JSON string over WebSocket.
                    base64::engine::general_purpose::STANDARD.encode(jpeg_buf.as_slice())
                }
                _ => {
                    warn!("Failed to encode frame as JPEG");
                    continue;
                }
            };

            // Build the complete tracking frame
            let timestamp_ms = objects
                .first()
                .map(|_| {
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs_f64()
                        * 1000.0
                })
                .unwrap_or(0.0);

            let tracking_frame = TrackingFrame {
                timestamp_ms,
                frame_base64,
                objects,
                inter_tool_distance,
                collision_warning,
            };

            // Serialize to JSON and broadcast to all WebSocket clients.
            // `let _ = ...` intentionally discards the error when there are
            // zero subscribers — this is normal when no clients are connected.
            match serde_json::to_string(&tracking_frame) {
                Ok(json) => {
                    let _ = tx.send(json);
                }
                Err(e) => {
                    warn!("Failed to serialize tracking frame: {}", e);
                }
            }

            // Sleep to maintain target frame rate.
            // A more precise approach would account for processing time,
            // but for a dashboard this is fine.
            std::thread::sleep(FRAME_INTERVAL);
        }
    });
}
