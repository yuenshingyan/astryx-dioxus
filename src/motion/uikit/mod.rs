#[cfg(target_arch = "wasm32")]
pub mod gestures;
pub mod progress_bar;
#[cfg(target_arch = "wasm32")]
pub mod scroll;
#[cfg(target_arch = "wasm32")]
pub mod segmented;
#[cfg(target_arch = "wasm32")]
pub mod springs;
#[cfg(any(target_arch = "wasm32", test))]
pub mod switch;
pub mod timing;
#[cfg(target_arch = "wasm32")]
pub mod zoom_media;
