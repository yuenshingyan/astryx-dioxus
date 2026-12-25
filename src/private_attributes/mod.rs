#[cfg(target_arch = "wasm32")]
pub(crate) mod haptic_switch;
#[cfg(target_arch = "wasm32")]
pub(crate) mod layer_portal_boundary;
pub(crate) mod layer_root;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod reduced_motion;
