//! Astryx `motion/uikit/progressBar.ts` reference and ProgressBar owner values.
//!
//! On Oct 23, 2026, the iOS 26.2 simulator's `UIProgressView` took 1,000 ms
//! for a whole-track fill, with a linear `[0, 0, 1, 1]` curve. Those timings
//! are reference only: ProgressBarTouch retargets on the full theme clock.
//! UIKit's default track was 4 pt tall and its empty fill had alpha 0. Astryx
//! uses its own 8 px track, and CSS owns the empty fill's paint.

/// Fixed reduced-motion busy pulse period, in milliseconds.
pub(crate) const REDUCED_MOTION_PULSE_MS: u32 = 2_000;
/// Minimum opacity of the reduced-motion busy pulse.
pub(crate) const REDUCED_MOTION_PULSE_FLOOR: f64 = 0.84;
/// UIKit's minimum nonzero fill width, measured in track heights.
pub(crate) const MINIMUM_FILL_HEIGHTS: u32 = 2;
