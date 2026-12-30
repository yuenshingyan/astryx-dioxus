//! UIKit clocks and curves. The reduced-motion fade shares the canonical move
//! curve, but its mandatory 200 ms duration is never a tempo role.

#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Object;

#[cfg(target_arch = "wasm32")]
pub(crate) use self::table::TimingTable;
#[cfg(target_arch = "wasm32")]
use super::super::roles::{RegistryError, with_roles};

pub(crate) const MOVE_CURVE: [f64; 4] = [0.42, 0.0, 0.58, 1.0];
pub(crate) const REDUCED_MOTION_CROSS_FADE_MS: f64 = 200.0;

#[cfg(target_arch = "wasm32")]
mod table;

#[cfg(target_arch = "wasm32")]
thread_local! {
    static TIMING: TimingTable = TimingTable::default();
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn press() -> Result<Object, RegistryError> {
    TIMING.with(TimingTable::press)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn reduced_motion_cross_fade() -> Result<Object, RegistryError> {
    TIMING.with(TimingTable::reduced_motion_cross_fade)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn timing() -> Result<Object, RegistryError> {
    // Both exported tables share the source's one press object. Isolated
    // contract instances still assemble their tables from their own press cache.
    let press = press()?;
    TIMING.with(|table| table.timing_with_press(press))
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn register_timing_table() -> Result<(), RegistryError> {
    TIMING.with(|table| with_roles(|registry| table.register_timing_table(registry)))
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn register_reduced_motion_cross_fade() -> Result<(), RegistryError> {
    TIMING.with(|table| with_roles(|registry| table.register_reduced_motion_cross_fade(registry)))
}
