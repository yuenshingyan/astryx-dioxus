//! Browser bindings for the path-included published Toast demo.

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod row;
#[cfg(target_arch = "wasm32")]
mod viewport;

/// Bind the mounted manual popover of the published Toast demo. Descendant
/// demo rows share this viewport's focus and announcement owner.
#[doc(hidden)]
pub fn use_demo_toast_viewport() -> impl Fn(MountedEvent) + 'static {
    #[cfg(target_arch = "wasm32")]
    return viewport::use_viewport();
    #[cfg(not(target_arch = "wasm32"))]
    |_: MountedEvent| {}
}

/// Bind a published demo row and return its mounted handler and dismiss action.
/// The caller removes its entry only when `on_remove` runs after the exit.
#[doc(hidden)]
pub fn use_demo_toast_row(
    on_remove: EventHandler<()>,
) -> (impl Fn(MountedEvent) + 'static, impl Fn() + 'static) {
    #[cfg(target_arch = "wasm32")]
    return row::use_row(on_remove);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = on_remove;
        (|_: MountedEvent| {}, || {})
    }
}
