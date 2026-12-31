//! Keyboard-cap geometry from Astryx `Layer/layerKeyboardClearance.ts`.
//! See `THIRD_PARTY_NOTICES.md`.

use super::settled_box::LayerBox;

pub(crate) const LAYER_KEYBOARD_CLEARANCE_PX: f64 = 10.0;
pub(crate) const LAYER_ANCHORED_ATTRIBUTE: &str = "data-layer-anchored";

/// The cap at the layer's own size, in layout pixels; clear layers keep their size.
pub(crate) fn keyboard_clearance_cap(
    box_: LayerBox,
    viewport_height: f64,
    inset: f64,
) -> Option<f64> {
    if inset <= 0.0 {
        return None;
    }
    let limit = viewport_height - inset - LAYER_KEYBOARD_CLEARANCE_PX;
    if box_.bottom() <= limit {
        return None;
    }
    Some((limit - box_.top).max(0.0))
}
