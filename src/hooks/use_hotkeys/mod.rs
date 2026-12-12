// Adapted from Meta Astryx hooks/useHotkeys.ts. See THIRD_PARTY_NOTICES.md.

use std::borrow::Cow;

#[cfg(target_arch = "wasm32")]
mod browser;

/// The original browser `KeyboardEvent`, passed synchronously to a matched registration.
#[cfg(target_arch = "wasm32")]
pub use web_sys::KeyboardEvent as HotkeyEvent;

/// A browser-only event. Server rendering never produces one.
#[cfg(not(target_arch = "wasm32"))]
pub enum HotkeyEvent {}

/// One app-wide keyboard shortcut registration.
pub struct Hotkey {
    /// A `+`-separated combo, such as `mod+k`, `?`, or `escape`.
    /// The final token matches `event.key` case-insensitively. Use `plus` for `+`;
    /// `esc`, `return`, `space`, and the short arrow names are also supported.
    /// Ctrl, Meta and Alt must match exactly. Shift is only required when listed.
    pub keys: Cow<'static, str>,
    /// Called with the original event after `preventDefault()` has been called.
    pub on_press: Box<dyn Fn(HotkeyEvent)>,
    /// Allow this shortcut in input, textarea, select, and contenteditable targets.
    pub allow_in_inputs: bool,
    /// Suspend this entry without removing the window listener.
    pub is_disabled: bool,
}

impl Hotkey {
    /// Registers a shortcut that is enabled and skips typing targets by default.
    pub fn new(
        keys: impl Into<Cow<'static, str>>,
        on_press: impl Fn(HotkeyEvent) + 'static,
    ) -> Self {
        Self {
            keys: keys.into(),
            on_press: Box::new(on_press),
            allow_in_inputs: false,
            is_disabled: false,
        }
    }
}

/// Listens for app-level shortcuts, not for focus-scoped list or grid navigation.
///
/// The first eligible match wins. Already prevented events and IME keydowns are
/// ignored. Use the character the layout produces (`?`, not `shift+/`). `mod`
/// uses the same Apple platform detection as `Kbd`: Command on Apple platforms,
/// Ctrl otherwise. Pass the same combo to both to keep display and behavior aligned.
///
/// One window listener is retained for each mounted hook. Rerenders replace the
/// registrations without resubscribing. The hook does nothing on the server.
///
/// For global single-character shortcuts, give users an off switch (via
/// `is_disabled`) or a way to remap them to a modified combo (WCAG 2.1.4).
pub fn use_hotkeys(hotkeys: impl IntoIterator<Item = Hotkey>) {
    #[cfg(target_arch = "wasm32")]
    browser::use_window_hotkeys(hotkeys);
    #[cfg(not(target_arch = "wasm32"))]
    drop(hotkeys);
}
