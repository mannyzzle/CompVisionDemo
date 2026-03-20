use crate::constants::{DEFAULT_FRAME_HEIGHT, DEFAULT_FRAME_WIDTH, MAX_TRACKED_OBJECTS};

/// Application configuration.
pub struct AppConfig {
    pub frame_width: u32,
    pub frame_height: u32,
    pub max_objects: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            frame_width: DEFAULT_FRAME_WIDTH,
            frame_height: DEFAULT_FRAME_HEIGHT,
            max_objects: MAX_TRACKED_OBJECTS,
        }
    }
}
