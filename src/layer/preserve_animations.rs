//! Adapted from Astryx `Layer/preserveAnimations.ts`, pin
//! 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.

#![cfg(target_arch = "wasm32")]

use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::motion::carry_animations::{restore_animations, save_animation, subtree_animations};

/// Run a synchronous display suppression/restoration, then restore recreated
/// CSS animations and transitions without disturbing surviving animations.
/// `reset` must return the element to rendering before it returns, even on error.
pub(crate) fn preserve_animations(
    root: &Element,
    reset: impl FnOnce() -> Result<(), JsValue>,
) -> Result<(), JsValue> {
    let Some(before) = subtree_animations(root)? else {
        return reset();
    };
    let saved = before
        .iter()
        .map(save_animation)
        .collect::<Result<Vec<_>, _>>()?;
    let reset_result = reset();
    let restored = restore_animations(root, &saved, &before);
    reset_result.and(restored)
}
