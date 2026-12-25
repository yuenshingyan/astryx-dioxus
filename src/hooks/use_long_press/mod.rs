// Adapted from Astryx useLongPress. See THIRD_PARTY_NOTICES.md.

use dioxus::html::onmounted;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod bindings;
#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(any(target_arch = "wasm32", test))]
mod state;

const DEFAULT_MOVE_CANCEL_PX: f64 = 10.0;

/// The initial touch's viewport coordinates in CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongPressPoint {
    /// Horizontal client coordinate.
    pub x: f64,
    /// Vertical client coordinate.
    pub y: f64,
}

/// Settings for [`use_long_press`].
#[derive(Clone, Copy, PartialEq)]
pub struct UseLongPressOptions {
    /// Required callback; receives the original point, not the last movement or lift point.
    pub on_long_press: EventHandler<LongPressPoint>,
    /// When true, touch handlers are inert and any pending hold is dropped.
    pub disabled: bool,
    /// Hold duration in milliseconds. Values above the browser timeout limit are capped.
    pub delay_ms: u32,
    /// Movement strictly past this tolerance on either axis cancels a pending hold.
    /// Negative or non-finite values fall back to the default.
    pub move_cancel_px: f64,
}

impl UseLongPressOptions {
    /// Creates enabled options with a 500 ms delay and a 10 px tolerance on each axis.
    pub fn new(on_long_press: EventHandler<LongPressPoint>) -> Self {
        Self {
            on_long_press,
            disabled: false,
            delay_ms: 500,
            move_cancel_px: DEFAULT_MOVE_CANCEL_PX,
        }
    }
}

/// Bindings for one long-press target in the hook owner's component.
#[derive(Clone, Copy)]
pub struct UseLongPress {
    mounted: Callback<MountedEvent>,
}

impl UseLongPress {
    /// Spread these attributes on a single element to bind the four native touch handlers.
    /// The binding uses `onmounted` to retain the native event clock and does not handle
    /// pointer or keyboard events. No touch listeners are installed when server rendering.
    pub fn attributes(self) -> Vec<Attribute> {
        vec![onmounted(move |event| self.mounted.call(event))]
    }
}

/// Detects a single-finger touch hold. Pair it with a separate pointer `contextmenu`
/// handler for cursor-positioned surfaces, and keep primary actions reachable through
/// visible, keyboard-operable controls.
///
/// A qualifying touch reports once, including when a busy page handles the lift before
/// the hold timer runs. Unmounting the hook owner cancels detection.
pub fn use_long_press(options: UseLongPressOptions) -> UseLongPress {
    #[cfg(target_arch = "wasm32")]
    let mounted = dom::use_binding(options);
    #[cfg(not(target_arch = "wasm32"))]
    let mounted = {
        let _ = options;
        use_callback(|_: MountedEvent| ())
    };
    UseLongPress { mounted }
}
