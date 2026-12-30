//! Pure presentation geometry from the pinned `Switch/switchTouch.ts`.
//! Gesture flip thresholds and release commits remain the controller's responsibility.

#![cfg(any(target_arch = "wasm32", test))]

#[cfg(target_arch = "wasm32")]
use crate::motion::uikit::switch::{
    LIFTED_THUMB_SIZE, MINIMUM_LIFT_MS, RUBBER_BAND_COEFFICIENT, RUBBER_BAND_DIMENSION, THUMB_SIZE,
    TRACK_SIZE,
};

#[cfg(all(test, not(target_arch = "wasm32")))]
use super::switch_measurements::{
    LIFTED_THUMB_SIZE, MINIMUM_LIFT_MS, RUBBER_BAND_COEFFICIENT, RUBBER_BAND_DIMENSION, THUMB_SIZE,
    TRACK_SIZE,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ThumbSize {
    pub(crate) width: f64,
    pub(crate) height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SwitchTouchGeometry {
    pub(crate) track_width: f64,
    pub(crate) track_height: f64,
    pub(crate) thumb_width: f64,
    pub(crate) thumb_height: f64,
    pub(crate) inset: f64,
    pub(crate) travel: f64,
    pub(crate) lift_scale_x: f64,
    pub(crate) lift_scale_y: f64,
    pub(crate) rubber_band_dimension: f64,
    /// Source geometry only; this does not replace the controller's flip policy.
    pub(crate) flip_distance: f64,
}

/// Offsets run from the off end toward the on end; the caller mirrors for RTL.
pub(crate) fn switch_touch_geometry(
    track_width: f64,
    track_height: f64,
    thumb: Option<ThumbSize>,
) -> SwitchTouchGeometry {
    let thumb_height = thumb.map_or(track_height * THUMB_SIZE[1] / TRACK_SIZE[1], |size| {
        size.height
    });
    let thumb_width = thumb.map_or(track_width * THUMB_SIZE[0] / TRACK_SIZE[0], |size| {
        size.width
    });
    let inset = ((track_height - thumb_height) / 2.0).max(0.0);
    let lift_scale = (LIFTED_THUMB_SIZE[0] / THUMB_SIZE[0])
        .min(LIFTED_THUMB_SIZE[1] / THUMB_SIZE[1])
        .min(if thumb_width > 0.0 {
            1.0 + inset / thumb_width
        } else {
            1.0
        })
        .min(if thumb_height > 0.0 {
            1.0 + inset / thumb_height
        } else {
            1.0
        })
        .max(1.0);
    let lift_growth = thumb_width * (lift_scale - 1.0) / 2.0;
    SwitchTouchGeometry {
        track_width,
        track_height,
        thumb_width,
        thumb_height,
        inset,
        travel: (track_width - thumb_width - 2.0 * inset).max(0.0),
        lift_scale_x: lift_scale,
        lift_scale_y: lift_scale,
        rubber_band_dimension: (RUBBER_BAND_DIMENSION * track_height / TRACK_SIZE[1])
            .min(inset - lift_growth)
            .max(0.0),
        flip_distance: (track_width - thumb_width).max(0.0),
    }
}

// These local dependencies preserve motion/rubberBand.ts's clamp/inverse formulas.
// They stay private until that shared source module has its own Rust owner.
fn rubber_band(overflow: f64, dimension: f64) -> f64 {
    if dimension <= 0.0 || dimension.is_nan() {
        return 0.0;
    }
    let banded =
        (1.0 - 1.0 / (overflow.abs() * RUBBER_BAND_COEFFICIENT / dimension + 1.0)) * dimension;
    if overflow < 0.0 { -banded } else { banded }
}

fn rubber_band_inverse(displayed: f64, dimension: f64) -> f64 {
    if dimension <= 0.0 || dimension.is_nan() {
        return 0.0;
    }
    let magnitude = displayed.abs();
    let raw = if magnitude >= dimension {
        f64::INFINITY
    } else {
        ((dimension / RUBBER_BAND_COEFFICIENT) * magnitude) / (dimension - magnitude)
    };
    if displayed < 0.0 { -raw } else { raw }
}

/// Unband a caught thumb before adding translation, avoiding a mid-flight jump.
pub(crate) fn drag_target(start: f64, translation: f64, geometry: &SwitchTouchGeometry) -> f64 {
    let dimension = geometry.rubber_band_dimension;
    let travel = geometry.travel;
    let raw = if start < 0.0 {
        rubber_band_inverse(start, dimension)
    } else if start > travel {
        travel + rubber_band_inverse(start - travel, dimension)
    } else {
        start
    } + translation;
    if raw < 0.0 {
        rubber_band(raw, dimension)
    } else if raw > travel {
        travel + rubber_band(raw - travel, dimension)
    } else {
        raw
    }
}

/// Document-timeline milliseconds; `None` selects UIKit's measured minimum.
pub(crate) fn settle_time(release_time: f64, lift_time: f64, minimum_lift_ms: Option<f64>) -> f64 {
    release_time.max(lift_time + minimum_lift_ms.unwrap_or(MINIMUM_LIFT_MS))
}

#[cfg(test)]
mod tests {
    use super::{ThumbSize, drag_target, settle_time, switch_touch_geometry};

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-10, "{actual} != {expected}");
    }

    #[test]
    fn measured_track_keeps_lift_and_banding_inside_its_bounds() {
        let geometry = switch_touch_geometry(63.0, 28.0, None);
        assert_eq!(geometry.track_width, 63.0);
        assert_eq!(geometry.track_height, 28.0);
        assert_eq!(geometry.thumb_width, 37.0);
        assert_eq!(geometry.thumb_height, 24.0);
        assert_eq!(geometry.inset, 2.0);
        assert_eq!(geometry.travel, 22.0);
        assert_eq!(geometry.flip_distance, 26.0);
        assert_close(geometry.lift_scale_x, 39.0 / 37.0);
        assert_eq!(geometry.lift_scale_x, geometry.lift_scale_y);
        assert_close(geometry.rubber_band_dimension, 1.0);
        let growth = geometry.thumb_width * (geometry.lift_scale_x - 1.0) / 2.0;
        let left = drag_target(0.0, -10_000.0, &geometry);
        let right = drag_target(geometry.travel, 10_000.0, &geometry);
        assert!(geometry.inset + left - growth > 0.0);
        assert!(geometry.inset + right + geometry.thumb_width + growth < geometry.track_width);
    }

    #[test]
    fn measured_thumb_overrides_proportions_and_degenerate_tracks_do_not_lift() {
        let geometry = switch_touch_geometry(
            48.0,
            28.0,
            Some(ThumbSize {
                width: 20.0,
                height: 20.0,
            }),
        );
        assert_eq!(geometry.thumb_width, 20.0);
        assert_eq!(geometry.thumb_height, 20.0);
        assert_eq!(geometry.inset, 4.0);
        assert_eq!(geometry.travel, 20.0);
        assert_close(geometry.lift_scale_x, 1.2);
        assert_close(geometry.rubber_band_dimension, 2.0);
        let zero = switch_touch_geometry(0.0, 0.0, None);
        assert_eq!(zero.travel, 0.0);
        assert_eq!(zero.lift_scale_x, 1.0);
        assert_eq!(zero.rubber_band_dimension, 0.0);
        assert_eq!(drag_target(0.0, 30.0, &zero), 0.0);
    }

    #[test]
    fn scaled_track_preserves_proportions() {
        let geometry = switch_touch_geometry(126.0, 56.0, None);
        assert_eq!(geometry.thumb_width, 74.0);
        assert_eq!(geometry.thumb_height, 48.0);
        assert_eq!(geometry.inset, 4.0);
        assert_eq!(geometry.travel, 44.0);
        assert_close(geometry.rubber_band_dimension, 2.0);
    }

    #[test]
    fn caught_banded_thumb_is_continuous_and_resumes_the_original_drag() {
        let geometry = switch_touch_geometry(63.0, 28.0, None);
        assert_eq!(drag_target(5.0, 3.0, &geometry), 8.0);
        for (start, translation) in [(0.0, -10.0), (geometry.travel, 10.0)] {
            let caught = drag_target(start, translation, &geometry);
            assert_close(drag_target(caught, 0.0, &geometry), caught);
            assert_close(drag_target(caught, -translation, &geometry), start);
            assert_close(
                drag_target(caught, translation, &geometry),
                drag_target(start, translation * 2.0, &geometry),
            );
        }
    }

    #[test]
    fn settling_waits_for_the_minimum_lift_but_not_past_a_late_release() {
        assert_eq!(settle_time(150.0, 100.0, None), 335.0);
        assert_eq!(settle_time(500.0, 100.0, None), 500.0);
        assert_eq!(settle_time(150.0, 100.0, Some(80.0)), 180.0);
        assert_eq!(settle_time(150.0, 100.0, Some(0.0)), 150.0);
    }
}
