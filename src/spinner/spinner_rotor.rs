// Adapted from Astryx Spinner/spinnerRotor.ts. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::RotorRegistration;

/// Attach every rotor through the same document-local, single-frame phase batch.
/// Geometry stays in CSS; this hook never measures a ring.
pub(super) fn use_rotation_phase() -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        let registration = use_hook(|| Rc::new(RefCell::new(None::<RotorRegistration>)));
        let cleanup = registration.clone();
        use_drop(move || {
            let previous = cleanup.borrow_mut().take();
            drop(previous);
        });
        EventHandler::new(move |event: MountedEvent| {
            // Cancel the old registration before enrolling a remounted rotor.
            let previous = registration.borrow_mut().take();
            drop(previous);
            let next = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .and_then(RotorRegistration::attach);
            drop(registration.replace(next));
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    EventHandler::new(|_| {})
}
