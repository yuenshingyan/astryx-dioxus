//! Meta Astryx `privateAttributes/hapticSwitch.stylex.ts`, pin
//! 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.

#![cfg(target_arch = "wasm32")]

use wasm_bindgen::JsCast;
use web_sys::{Element, EventTarget};

/// Identifies the hidden haptic switch without depending on gesture haptics.
pub(crate) fn is_haptic_switch(target: Option<&EventTarget>) -> bool {
    target
        .and_then(|target| target.dyn_ref::<Element>())
        .is_some_and(|element| element.has_attribute("data-astryx-haptic-switch"))
}
