//! Pinned `motion/uikit/switch.ts` measurements: iOS 26.2 UIKit lab, Oct 23, 2026.
//! Geometry is native-testable; role objects exist only in the browser.

#![cfg(any(target_arch = "wasm32", test))]

pub const TRACK_SIZE: [f64; 2] = [63.0, 28.0];
pub const THUMB_SIZE: [f64; 2] = [37.0, 24.0];
pub const LIFTED_THUMB_SIZE: [f64; 2] = [58.0, 38.333];
pub const MINIMUM_LIFT_MS: f64 = 235.0;
pub const RUBBER_BAND_COEFFICIENT: f64 = 0.55;
pub const RUBBER_BAND_DIMENSION: f64 = 12.0;

#[cfg(target_arch = "wasm32")]
#[path = "switch/table.rs"]
mod table;

#[cfg(target_arch = "wasm32")]
pub use self::table::{register_switch_table, switch_control};
