use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod policy;

/// Bind the hover preview to the mounted popover and its `{id}-trigger`.
/// Ordinary click, focus, and dismissal behavior still belongs to the caller.
pub(crate) fn use_menu_hover(request: EventHandler<bool>) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::use_controller(request)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = request;
        use_callback(|_| ())
    }
}
