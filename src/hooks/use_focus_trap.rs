use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod dom;

/// Configuration for [`use_focus_trap`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UseFocusTrapOptions {
    /// Whether the mounted container currently traps keyboard focus.
    pub is_active: bool,
    /// Invoked for an unhandled Escape pressed while focus is inside the active trap.
    pub on_escape: Option<EventHandler<()>>,
}

/// Mount binding and imperative initial-focus operation for a focus trap.
#[derive(Clone, Copy)]
pub struct UseFocusTrap {
    /// Attach to the container's `onmounted`.
    pub container_ref: EventHandler<MountedEvent>,
    focus_first: Callback<(), bool>,
}

impl UseFocusTrap {
    /// Focus the first eligible descendant after the container mounts.
    /// Returns whether focus was placed. Call explicitly when opening a dialog.
    pub fn focus_first(&self) -> bool {
        self.focus_first.call(())
    }
}

/// Keep Tab navigation inside a mounted dialog region while it is active.
///
/// Attach [`UseFocusTrap::container_ref`] before calling [`UseFocusTrap::focus_first`]
/// so the trap can record the opener before moving focus. Closing or unmounting
/// returns focus if it entered the trap and has not already settled elsewhere.
/// The caller owns dialog semantics, background interaction and light dismissal;
/// this hook is not intended for tooltips or ordinary dropdowns. It installs no
/// behavior and changes no markup on non-browser renderers.
pub fn use_focus_trap(options: UseFocusTrapOptions) -> UseFocusTrap {
    #[cfg(target_arch = "wasm32")]
    {
        dom::use_controller(options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = options;
        UseFocusTrap {
            container_ref: use_callback(|_| ()),
            focus_first: use_callback(|()| false),
        }
    }
}
