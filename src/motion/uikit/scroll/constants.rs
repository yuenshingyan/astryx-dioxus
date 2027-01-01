//! UIKit's measured UIScrollView rates and touch constants.

pub const NORMAL_DECELERATION_RATE: f64 = 0.998;
pub const FAST_DECELERATION_RATE: f64 = 0.99;
pub const RUBBER_BAND_COEFFICIENT: f64 = 0.55;
pub const DELAYS_CONTENT_TOUCHES_MS: u32 = 150;
pub const SCROLL_TO_TOP_RATE: f64 = 0.99035;

// The source's critically damped approximation of the spring at an edge (M-S3).
pub const BOUNCE: (f64, f64) = (0.5, 0.0);
