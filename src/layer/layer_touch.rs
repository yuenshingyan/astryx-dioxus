//! Touch-only imports for Astryx Layer/LayerTouch.ts.

pub(crate) use super::use_layer_keyboard_clearance::LayerKeyboardClearance;

/// Logical insets that preserve the pre-cap block-start edge.
pub(crate) fn keyboard_lift_style(lift: Option<f64>) -> Option<(f64, f64)> {
    lift.map(|lift| (-lift, lift))
}
