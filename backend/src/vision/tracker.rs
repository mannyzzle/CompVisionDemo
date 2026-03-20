// vision/tracker.rs — Dual-object color tracking pipeline
//
// This is the core computer vision logic. It processes each camera frame to:
// 1. Detect two colored objects using HSV color thresholding
// 2. Track their positions across frames
// 3. Compute surgical-relevant metrics (velocity, tremor, smoothness)
//
// The pipeline mirrors what a real surgical robot vision system does:
// - Track instrument tips in real-time
// - Measure movement quality (tremor, smoothness)
// - Enforce workspace boundaries
// - Detect potential collisions between instruments

use std::collections::VecDeque;
use std::time::Instant;

use opencv::core::{self, Mat, Point, Scalar, Size, Vector, BORDER_DEFAULT};
use opencv::imgproc;
use tracing::warn;

use super::types::{ColorTarget, Point2D, TrackedObject};

/// How many recent positions to keep for tremor calculation.
/// At 15 fps, 30 frames ≈ 2 seconds of history.
const TREMOR_HISTORY_SIZE: usize = 30;

/// Minimum contour area (in pixels) to consider as a valid detection.
/// This filters out noise — small specks of matching color aren't real objects.
const MIN_CONTOUR_AREA: f64 = 500.0;

/// Distance threshold (pixels) below which a collision warning is triggered.
const COLLISION_DISTANCE_THRESHOLD: f64 = 50.0;

/// Tracks the state of a single object across frames.
/// This is necessary because metrics like velocity and tremor require
/// comparing the current position to previous positions.
struct ObjectState {
    /// Ring buffer of recent positions for tremor calculation
    position_history: VecDeque<Point2D>,
    /// Position from the previous frame (for velocity calculation)
    prev_position: Option<Point2D>,
    /// Velocity from the previous frame (for acceleration calculation)
    prev_velocity: Option<Point2D>,
    /// Previous acceleration (for jerk/smoothness calculation)
    prev_acceleration: f64,
}

impl ObjectState {
    fn new() -> Self {
        Self {
            position_history: VecDeque::with_capacity(TREMOR_HISTORY_SIZE),
            prev_position: None,
            prev_velocity: None,
            prev_acceleration: 0.0,
        }
    }
}

/// The main tracker that processes frames and produces tracking data.
///
/// It holds the color targets to detect, per-object tracking state,
/// workspace boundaries, and timing information.
pub struct DualTracker {
    /// The two colors to track (e.g., blue and green)
    targets: [ColorTarget; 2],
    /// Per-object tracking state (position history, previous velocity, etc.)
    states: [ObjectState; 2],
    /// Workspace boundaries as (x_min, y_min, x_max, y_max).
    /// Objects outside these bounds trigger an out-of-bounds warning.
    workspace_bounds: (f64, f64, f64, f64),
    /// When the tracker was created — used for timestamping
    start_time: Instant,
    /// Timestamp of the previous frame — used to compute delta time (dt)
    prev_frame_time: Option<Instant>,
}

impl DualTracker {
    /// Create a new tracker with the given color targets.
    ///
    /// `frame_width` and `frame_height` define the workspace boundaries.
    /// We inset them by 10% to create a "safe zone" — objects near the
    /// edge of the frame are considered out of bounds.
    pub fn new(targets: [ColorTarget; 2], frame_width: f64, frame_height: f64) -> Self {
        // Define workspace as the inner 80% of the frame
        let margin_x = frame_width * 0.1;
        let margin_y = frame_height * 0.1;

        Self {
            targets,
            states: [ObjectState::new(), ObjectState::new()],
            workspace_bounds: (margin_x, margin_y, frame_width - margin_x, frame_height - margin_y),
            start_time: Instant::now(),
            prev_frame_time: None,
        }
    }

    /// Process a single camera frame and return tracking data for both objects.
    ///
    /// This is called ~15 times per second from the capture loop.
    /// The returned Vec always has exactly 2 elements (one per tracked object).
    pub fn process_frame(&mut self, frame: &Mat) -> (Vec<TrackedObject>, f64, bool) {
        let now = Instant::now();
        let _timestamp_ms = now.duration_since(self.start_time).as_secs_f64() * 1000.0;

        // Calculate time elapsed since last frame (in seconds).
        // This is crucial for computing velocity (pixels/second) rather than
        // pixels/frame, which would vary with frame rate.
        let dt = self
            .prev_frame_time
            .map(|prev| now.duration_since(prev).as_secs_f64())
            .unwrap_or(0.0);
        self.prev_frame_time = Some(now);

        // Convert the frame from BGR to HSV color space.
        // BGR (Blue-Green-Red) is OpenCV's default format for camera frames.
        // HSV (Hue-Saturation-Value) separates color from brightness,
        // making color detection more robust to lighting changes.
        let mut hsv = Mat::default();
        if let Err(e) = imgproc::cvt_color(frame, &mut hsv, imgproc::COLOR_BGR2HSV, 0, core::AlgorithmHint::ALGO_HINT_DEFAULT) {
            warn!("Failed to convert to HSV: {}", e);
            return (self.empty_result(), 0.0, false);
        }

        // Track each color target.
        // We clone the targets to avoid holding an immutable borrow on `self.targets`
        // while also needing a mutable borrow on `self.states` inside track_single_object.
        // Cloning two small ColorTarget structs is negligible cost.
        let targets = self.targets.clone();
        let mut objects = Vec::with_capacity(2);
        for (i, target) in targets.iter().enumerate() {
            let tracked = self.track_single_object(&hsv, target, i as u8, dt);
            objects.push(tracked);
        }

        // Compute inter-tool distance and collision warning
        let (distance, collision) = self.compute_inter_tool_metrics(&objects);

        (objects, distance, collision)
    }

    /// Track a single colored object in the HSV frame.
    ///
    /// The pipeline:
    /// 1. inRange:       Create a binary mask where target color pixels = white
    /// 2. Morphology:    Clean up the mask (remove noise, fill gaps)
    /// 3. findContours:  Find the outlines of white regions
    /// 4. Largest area:  Pick the biggest region (our object)
    /// 5. moments:       Calculate the centroid (center of mass)
    /// 6. Metrics:       Compute velocity, acceleration, tremor, smoothness
    fn track_single_object(
        &mut self,
        hsv: &Mat,
        target: &ColorTarget,
        id: u8,
        dt: f64,
    ) -> TrackedObject {
        let state = &mut self.states[id as usize];

        // Step 1: Create a binary mask using color thresholding.
        // `in_range` checks each pixel: if its HSV values fall within
        // [hsv_low, hsv_high], the output pixel is 255 (white), otherwise 0 (black).
        let mut mask = Mat::default();
        let low = Scalar::new(target.hsv_low[0], target.hsv_low[1], target.hsv_low[2], 0.0);
        let high = Scalar::new(target.hsv_high[0], target.hsv_high[1], target.hsv_high[2], 0.0);

        if core::in_range(hsv, &low, &high, &mut mask).is_err() {
            return self.undetected_object(id, &target.name);
        }

        // Step 2: Morphological operations to clean up the mask.
        // "Opening" (erode then dilate) removes small noise spots.
        // "Closing" (dilate then erode) fills small holes inside the object.
        let kernel = imgproc::get_structuring_element(
            imgproc::MORPH_ELLIPSE,
            Size::new(5, 5),
            Point::new(-1, -1), // center of kernel (default)
        );
        if let Ok(ref k) = kernel {
            let mut temp = Mat::default();
            // Opening: remove noise
            let _ = imgproc::morphology_ex(
                &mask,
                &mut temp,
                imgproc::MORPH_OPEN,
                k,
                Point::new(-1, -1),
                1,          // iterations
                BORDER_DEFAULT,
                Scalar::default(),
            );
            // Closing: fill small gaps
            let _ = imgproc::morphology_ex(
                &temp,
                &mut mask,
                imgproc::MORPH_CLOSE,
                k,
                Point::new(-1, -1),
                1,
                BORDER_DEFAULT,
                Scalar::default(),
            );
        }

        // Step 3: Find contours — the outlines of white regions in the mask.
        // RETR_EXTERNAL: only outermost contours (we don't care about holes)
        // CHAIN_APPROX_SIMPLE: compress straight segments to save memory
        let mut contours: Vector<Vector<Point>> = Vector::new();
        if imgproc::find_contours(
            &mask,
            &mut contours,
            imgproc::RETR_EXTERNAL,
            imgproc::CHAIN_APPROX_SIMPLE,
            Point::new(0, 0),
        )
        .is_err()
        {
            return self.undetected_object(id, &target.name);
        }

        // Step 4: Find the largest contour by area.
        // We assume the biggest matching-color blob is our target object.
        // Filter out tiny contours (< MIN_CONTOUR_AREA) to avoid noise.
        let mut best_contour_idx: Option<usize> = None;
        let mut best_area: f64 = 0.0;

        for i in 0..contours.len() {
            if let Ok(contour) = contours.get(i) {
                if let Ok(area) = imgproc::contour_area(&contour, false) {
                    if area > MIN_CONTOUR_AREA && area > best_area {
                        best_area = area;
                        best_contour_idx = Some(i);
                    }
                }
            }
        }

        // If no valid contour found, the object is not in frame
        let Some(idx) = best_contour_idx else {
            // Reset state when object disappears
            state.prev_position = None;
            state.prev_velocity = None;
            return self.undetected_object(id, &target.name);
        };

        // Step 5: Calculate the centroid using image moments.
        // Moments are weighted averages of pixel positions.
        // The centroid (center of mass) is at (m10/m00, m01/m00).
        let contour = contours.get(idx).unwrap();
        let moments = match imgproc::moments(&contour, false) {
            Ok(m) => m,
            Err(_) => return self.undetected_object(id, &target.name),
        };

        // m00 is the area — if zero, the contour is degenerate
        if moments.m00 < 1.0 {
            return self.undetected_object(id, &target.name);
        }

        let cx = moments.m10 / moments.m00;
        let cy = moments.m01 / moments.m00;
        let position = Point2D { x: cx, y: cy };

        // Step 6: Compute derived metrics
        // Note: We call these as free functions (not methods on &self) to avoid
        // borrow checker conflicts. We already hold a &mut borrow on self.states[id],
        // so we can't also borrow &self. This is a common Rust pattern — when you
        // need to split borrows, extract the logic into standalone functions.
        let (velocity, acceleration, smoothness) = if dt > 0.0 {
            compute_kinematics(state, &position, dt)
        } else {
            (None, 0.0, 0.0)
        };

        let tremor_score = compute_tremor(state, &position);

        let in_bounds = check_bounds(self.workspace_bounds, &position);

        // Update state for next frame
        state.prev_position = Some(position.clone());

        TrackedObject {
            id,
            detected: true,
            position: Some(position),
            velocity,
            acceleration,
            tremor_score,
            smoothness,
            in_bounds,
            color_name: target.name.clone(),
        }
    }

    /// Compute distance and collision status between two tracked objects.
    fn compute_inter_tool_metrics(&self, objects: &[TrackedObject]) -> (f64, bool) {
        if objects.len() < 2 {
            return (0.0, false);
        }

        match (&objects[0].position, &objects[1].position) {
            (Some(p1), Some(p2)) => {
                let dx = p1.x - p2.x;
                let dy = p1.y - p2.y;
                let distance = (dx * dx + dy * dy).sqrt();
                let collision = distance < COLLISION_DISTANCE_THRESHOLD;
                (distance, collision)
            }
            _ => (0.0, false),
        }
    }

    /// Create a TrackedObject for when detection fails.
    fn undetected_object(&self, id: u8, color_name: &str) -> TrackedObject {
        TrackedObject {
            id,
            detected: false,
            position: None,
            velocity: None,
            acceleration: 0.0,
            tremor_score: 0.0,
            smoothness: 0.0,
            in_bounds: false,
            color_name: color_name.to_string(),
        }
    }

    /// Create empty results for both objects (used on frame processing errors).
    fn empty_result(&self) -> Vec<TrackedObject> {
        vec![
            self.undetected_object(0, &self.targets[0].name),
            self.undetected_object(1, &self.targets[1].name),
        ]
    }
}

// ── Free functions ──────────────────────────────────────────────────
// These are outside the impl block to avoid borrow checker conflicts.
// When track_single_object holds a &mut borrow on self.states[id],
// we can't also call &self methods. Making these standalone functions
// that take explicit parameters solves the issue cleanly.

/// Compute velocity, acceleration, and smoothness from position history.
///
/// These are finite-difference approximations:
/// - velocity = Δposition / Δtime
/// - acceleration = |Δvelocity / Δtime|
/// - jerk = |Δacceleration / Δtime|  (smoothness is inverse of jerk)
fn compute_kinematics(
    state: &mut ObjectState,
    position: &Point2D,
    dt: f64,
) -> (Option<Point2D>, f64, f64) {
    let velocity = state.prev_position.as_ref().map(|prev| Point2D {
        x: (position.x - prev.x) / dt,
        y: (position.y - prev.y) / dt,
    });

    let acceleration = match (&velocity, &state.prev_velocity) {
        (Some(vel), Some(prev_vel)) => {
            let dvx = vel.x - prev_vel.x;
            let dvy = vel.y - prev_vel.y;
            (dvx * dvx + dvy * dvy).sqrt() / dt
        }
        _ => 0.0,
    };

    // Smoothness: inverse of jerk (rate of change of acceleration).
    // We add 1.0 to avoid division by zero. Higher = smoother.
    let jerk = if dt > 0.0 {
        (acceleration - state.prev_acceleration).abs() / dt
    } else {
        0.0
    };
    let smoothness = 1.0 / (1.0 + jerk);

    // Save for next frame
    state.prev_velocity = velocity.clone();
    state.prev_acceleration = acceleration;

    (velocity, acceleration, smoothness)
}

/// Compute tremor score as the standard deviation of recent positions.
///
/// Tremor manifests as high-frequency oscillation around a mean position.
/// A high standard deviation in the recent position history indicates tremor.
/// This is a real metric used in surgical skill assessment.
fn compute_tremor(state: &mut ObjectState, position: &Point2D) -> f64 {
    // Add current position to history ring buffer
    state.position_history.push_back(position.clone());
    if state.position_history.len() > TREMOR_HISTORY_SIZE {
        state.position_history.pop_front();
    }

    // Need at least 5 positions to compute a meaningful tremor score
    if state.position_history.len() < 5 {
        return 0.0;
    }

    // Calculate mean position
    let n = state.position_history.len() as f64;
    let mean_x: f64 = state.position_history.iter().map(|p| p.x).sum::<f64>() / n;
    let mean_y: f64 = state.position_history.iter().map(|p| p.y).sum::<f64>() / n;

    // Standard deviation = sqrt(mean of squared distances from mean)
    let variance: f64 = state
        .position_history
        .iter()
        .map(|p| {
            let dx = p.x - mean_x;
            let dy = p.y - mean_y;
            dx * dx + dy * dy
        })
        .sum::<f64>()
        / n;

    variance.sqrt()
}

/// Check if a position is within the workspace boundaries.
fn check_bounds(bounds: (f64, f64, f64, f64), pos: &Point2D) -> bool {
    let (x_min, y_min, x_max, y_max) = bounds;
    pos.x >= x_min && pos.x <= x_max && pos.y >= y_min && pos.y <= y_max
}

/// Default color targets: blue and green.
/// These HSV ranges work well for brightly colored markers under typical indoor lighting.
///
/// HSV reminder (OpenCV convention):
/// - Hue: 0-179 (NOT 0-360 — OpenCV halves the hue to fit in a byte)
/// - Saturation: 0-255 (0 = gray, 255 = fully saturated)
/// - Value: 0-255 (0 = black, 255 = bright)
pub fn default_targets() -> [ColorTarget; 2] {
    [
        ColorTarget {
            name: "blue".to_string(),
            hsv_low: [100.0, 100.0, 50.0],
            hsv_high: [130.0, 255.0, 255.0],
        },
        ColorTarget {
            name: "green".to_string(),
            hsv_low: [40.0, 50.0, 50.0],
            hsv_high: [80.0, 255.0, 255.0],
        },
    ]
}
