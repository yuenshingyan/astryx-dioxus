pub use component::{Toast, ToastDismissReason, ToastProps, ToastType};
#[doc(hidden)]
pub use pattern_runtime::{use_demo_toast_row, use_demo_toast_viewport};
pub use toast_viewport::{ToastViewport, ToastViewportProps};
pub(crate) use types::ToastEntry;
pub use types::{
    ShowToastFn, ToastCollisionBehavior, ToastContentRenderFn, ToastContentRenderProps,
    ToastDismissFn, ToastInset, ToastOptions, ToastPosition,
};
pub use use_toast::use_toast;

#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
mod pattern_runtime;
#[cfg(target_arch = "wasm32")]
mod toast_gesture;
#[cfg(target_arch = "wasm32")]
mod toast_timer;
mod toast_viewport;
mod types;
mod use_toast;
