use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod bindings;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod color;

/// Measures the mounted media owner's parent when the mode is automatic.
pub(crate) fn use_auto_media_mode(
    id: String,
    mode: &'static str,
    fallback: &'static str,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::use_browser_mode(id, mode, fallback)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, mode, fallback);
        use_callback(|_| ())
    }
}
