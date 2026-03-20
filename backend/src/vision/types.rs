// vision/types.rs — Data structures for the tracking pipeline
//
// These structs are serialized to JSON and sent over WebSocket to the frontend.
// The frontend has matching TypeScript interfaces in src/types/index.ts.
//
// Design note: We use `Option<T>` for fields that are only meaningful when an
// object is detected. Rust's Option is like TypeScript's `T | null` — it forces
// you to handle the "not present" case explicitly.

use serde::Serialize;

/// A 2D point representing position or velocity in pixel coordinates.
/// Origin (0,0) is the top-left corner of the camera frame.
#[derive(Debug, Clone, Serialize)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

/// Tracking data for a single colored object (one "surgical instrument").
#[derive(Debug, Clone, Serialize)]
pub struct TrackedObject {
    /// Object identifier: 0 or 1 (for the two tracked instruments)
    pub id: u8,

    /// Whether the object was found in the current frame
    pub detected: bool,

    /// Centroid position in pixels (None if not detected)
    pub position: Option<Point2D>,

    /// Velocity in pixels/second (None if not enough history)
    pub velocity: Option<Point2D>,

    /// Acceleration magnitude in pixels/second² (0.0 if not enough history)
    pub acceleration: f64,

    /// Tremor score: standard deviation of recent positions.
    /// High values indicate shaky/unstable instrument movement.
    /// In real surgical robotics, tremor detection is critical for safety.
    pub tremor_score: f64,

    /// Smoothness metric (inverse jerk). Higher = smoother movement.
    /// Jerk is the rate of change of acceleration — jerky movements indicate
    /// poor control, which is a key metric in surgical skill assessment.
    pub smoothness: f64,

    /// Whether the object is within the defined workspace boundaries.
    /// In surgical robotics, workspace limits prevent the instrument from
    /// moving outside the safe operating zone.
    pub in_bounds: bool,

    /// Display name for this object's target color (e.g., "blue", "green")
    pub color_name: String,
}

/// A complete frame of tracking data, sent over WebSocket ~15 times per second.
#[derive(Debug, Clone, Serialize)]
pub struct TrackingFrame {
    /// Timestamp in milliseconds since the tracking session started
    pub timestamp_ms: f64,

    /// The camera frame encoded as a base64 JPEG string.
    /// The frontend renders this as: <img src="data:image/jpeg;base64,{this}" />
    pub frame_base64: String,

    /// Tracking data for both objects (always length 2)
    pub objects: Vec<TrackedObject>,

    /// Euclidean distance between the two tracked objects (pixels).
    /// Only meaningful when both objects are detected.
    pub inter_tool_distance: f64,

    /// True when the two objects are dangerously close.
    /// In surgical robotics, instrument collision can cause tissue damage.
    pub collision_warning: bool,
}

/// Configuration for a color to track.
/// HSV (Hue, Saturation, Value) is used instead of RGB because it separates
/// color information from brightness, making detection more robust to lighting changes.
#[derive(Debug, Clone)]
pub struct ColorTarget {
    /// Display name (e.g., "blue")
    pub name: String,

    /// Lower bound of the HSV range: [hue, saturation, value]
    /// Hue ranges 0-179 in OpenCV (not 0-360!)
    pub hsv_low: [f64; 3],

    /// Upper bound of the HSV range: [hue, saturation, value]
    pub hsv_high: [f64; 3],
}
