//! UIKit's measured UIScrollView rates and touch constants.

pub(crate) const NORMAL_DECELERATION_RATE: f64 = 0.998;
pub(crate) const FAST_DECELERATION_RATE: f64 = 0.99;
pub(crate) const RUBBER_BAND_COEFFICIENT: f64 = 0.55;
pub(crate) const DELAYS_CONTENT_TOUCHES_MS: u32 = 150;
pub(crate) const SCROLL_TO_TOP_RATE: f64 = 0.99035;

// The source's critically damped approximation of the spring at an edge (M-S3).
pub(crate) const BOUNCE: (f64, f64) = (0.5, 0.0);
