//! Dioxus attachment owner adapted from Astryx hooks/usePanGesture.ts.

#[cfg(target_arch = "wasm32")]
mod browser;

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::Controller;
use crate::{PanGestureError, PanGestureEvent, PanGestureOptions};

/// Mounted binding and recoverable attachment errors for [`use_pan_gesture`].
///
/// Call [`Self::on_mounted`] from the target element's mounted handler. The hook
/// retains one pan for that element. Changing its axis replaces the pan; changing
/// the callback does not. Replacement and unmount suppress cancellation reports
/// from the outgoing attachment. Pan reports do not update hook signals.
#[derive(Clone, Copy)]
pub struct UsePanGesture {
    mounted: Callback<MountedEvent, Result<(), PanGestureError>>,
    error: ReadSignal<Option<PanGestureError>>,
}

impl UsePanGesture {
    /// Attach to this committed DOM element, replacing a different mounted node.
    ///
    /// Non-browser mounted data returns [`PanGestureError::InvalidTarget`]. The
    /// hook can still be called during server rendering without accessing a DOM.
    pub fn on_mounted(&self, event: MountedEvent) -> Result<(), PanGestureError> {
        self.mounted.call(event)
    }

    /// Read the latest attachment error, including failures during axis changes.
    /// Reading this value subscribes the calling component to error changes only.
    pub fn error(&self) -> Option<PanGestureError> {
        self.error.read().clone()
    }
}

/// Report browser drags through the latest committed callback.
///
/// Bind the returned handle with `onmounted: move |event| { let _ =
/// pan.on_mounted(event); }` and render or otherwise handle [`UsePanGesture::error`]
/// in the application. The caller owns the effects of each report. This hook owns
/// attachment, axis changes, and silent cleanup; it does not render drag state.
#[cfg(target_arch = "wasm32")]
pub fn use_pan_gesture(
    options: PanGestureOptions,
    on_pan: EventHandler<PanGestureEvent>,
) -> UsePanGesture {
    let error = use_signal(|| None);
    let controller = use_hook(move || Controller::new(options, on_pan));
    let cleanup = controller.clone();
    use_drop(move || cleanup.detach());

    let committed = controller.clone();
    // The upstream ref owner checks node identity after every committed render,
    // not just when the axis changes. This also releases a removed target.
    let mut effect = use_effect(move || {
        record_error(error, &committed.configure(options, on_pan));
    });
    effect.mark_dirty();
    let mounted = use_callback(move |event: MountedEvent| {
        let result = controller.mount(event, options, on_pan);
        record_error(error, &result);
        result
    });
    UsePanGesture {
        mounted,
        error: error.into(),
    }
}

/// SSR-safe counterpart of the browser pan hook.
///
/// Rendering installs no gesture. A mounted event without browser DOM data
/// reports [`PanGestureError::InvalidTarget`] through both the result and handle.
#[cfg(not(target_arch = "wasm32"))]
pub fn use_pan_gesture(
    _options: PanGestureOptions,
    _on_pan: EventHandler<PanGestureEvent>,
) -> UsePanGesture {
    let error = use_signal(|| None);
    let mounted = use_callback(move |_: MountedEvent| {
        let result = Err(PanGestureError::InvalidTarget);
        record_error(error, &result);
        result
    });
    UsePanGesture {
        mounted,
        error: error.into(),
    }
}

fn record_error(mut error: Signal<Option<PanGestureError>>, result: &Result<(), PanGestureError>) {
    let next = result.as_ref().err().cloned();
    if *error.peek() != next {
        error.set(next);
    }
}
