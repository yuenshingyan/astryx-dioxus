//! UIKit clocks and curves. The reduced-motion fade shares the canonical move
//! curve, but its mandatory 200 ms duration is never a tempo role.

pub(crate) const MOVE_CURVE: [f64; 4] = [0.42, 0.0, 0.58, 1.0];
pub(crate) const REDUCED_MOTION_CROSS_FADE_MS: f64 = 200.0;

#[cfg(target_arch = "wasm32")]
mod table;

#[cfg(target_arch = "wasm32")]
pub(crate) use self::table::{
    TimingTable, legacy_timing, press, reduced_motion_cross_fade,
    register_reduced_motion_cross_fade, register_timing_table, timing,
};
