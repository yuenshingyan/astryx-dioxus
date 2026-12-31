//! Android keyboard timing from Astryx `motion/android/keyboard.ts`.
//! See `THIRD_PARTY_NOTICES.md`. Kept separate from the keyboard model.

pub(crate) const SHOW_MS: f64 = 267.0;
pub(crate) const SHOW_CURVE: [f64; 4] = [0.1, 0.0, 0.0, 1.0];
pub(crate) const SHOW_REPORT_LAG_MS: f64 = 25.0;
pub(crate) const HIDE_MS: f64 = 167.0;
pub(crate) const HIDE_CURVE: [f64; 4] = [0.3, 0.1, 0.2, 0.9];
pub(crate) const HIDE_AFTER_BLUR_MS: f64 = 16.0;
pub(crate) const HIDE_REPORT_LAG_MS: f64 = 33.0;
