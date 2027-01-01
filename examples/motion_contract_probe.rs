//! Standalone wasm-bindgen entry point for the Node motion contracts.

#[cfg(target_arch = "wasm32")]
use astryx_dioxus::motion_internals as motion;
#[cfg(target_arch = "wasm32")]
mod animator {
    pub use astryx_dioxus::{
        AnimatorChannel, AnimatorFuture, AnimatorHandle, AnimatorOptions, AnimatorValues,
        create_animator,
    };
}
#[cfg(target_arch = "wasm32")]
#[path = "motion_contract_probe/private_attributes.rs"]
mod private_attributes;
#[cfg(target_arch = "wasm32")]
#[path = "motion_contract_probe/utils.rs"]
mod utils;

#[cfg(target_arch = "wasm32")]
#[path = "motion_contract_probe/engine.rs"]
mod engine;
#[cfg(target_arch = "wasm32")]
#[path = "motion_contract_probe/factory.rs"]
mod factory;
#[cfg(target_arch = "wasm32")]
#[path = "motion_contract_probe/math.rs"]
mod math;
#[cfg(target_arch = "wasm32")]
#[path = "motion_contract_probe/roles.rs"]
mod roles;
#[cfg(target_arch = "wasm32")]
#[path = "motion_contract_probe/support.rs"]
mod support;

#[cfg(target_arch = "wasm32")]
#[path = "motion_probe/curve.rs"]
mod probe_curve;

// The contracts call the wasm exports directly; neither target launches Dioxus.
fn main() {}
