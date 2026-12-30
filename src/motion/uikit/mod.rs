#[cfg(target_arch = "wasm32")]
pub(crate) mod gestures;
pub(crate) mod progress_bar;
#[cfg(target_arch = "wasm32")]
pub(crate) mod scroll;
#[cfg(target_arch = "wasm32")]
pub(crate) mod segmented;
#[cfg(target_arch = "wasm32")]
pub(crate) mod springs;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod switch;
pub(crate) mod timing;
#[cfg(target_arch = "wasm32")]
pub(crate) mod zoom_media;
