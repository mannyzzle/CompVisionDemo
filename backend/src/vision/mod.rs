// vision/mod.rs — Computer vision module
//
// This module handles everything related to webcam capture and object tracking.
// It's split into three sub-modules:
//   - types:   Data structures for tracking results (serialized to JSON for the frontend)
//   - tracker: The computer vision pipeline (HSV color detection, contour analysis, metrics)
//   - capture: The camera capture loop that runs on a dedicated OS thread

pub mod capture;
pub mod tracker;
pub mod types;
