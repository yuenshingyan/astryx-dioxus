// Adapted from Astryx Text/TruncationTooltip.tsx. Text owns first interest.
#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::Interest;
#[cfg(target_arch = "wasm32")]
pub(crate) use self::browser::cut_text_on_keyboard_focus;

/// Bind hover, focus and completed contact taps to the last clamped Text answer.
/// Only Text decides if the first interest warrants mounting a retained surface.
pub(crate) fn use_truncation_tooltip(
    id: String,
    _text: String,
    is_enabled: bool,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut is_mounted = use_signal(|| false);
        let owner = use_hook(|| Rc::new(RefCell::new(None::<Interest>)));
        let cleanup = owner.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));
        let mounted_owner = owner.clone();
        use_effect(use_reactive(
            &(id.clone(), is_enabled),
            move |(id, is_enabled)| {
                if is_mounted() {
                    Interest::sync(&mut owner.borrow_mut(), id, is_enabled);
                }
            },
        ));
        EventHandler::new(move |_| {
            Interest::sync(&mut mounted_owner.borrow_mut(), id.clone(), is_enabled);
            is_mounted.set(true);
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, is_enabled);
        EventHandler::new(|_| {})
    }
}
