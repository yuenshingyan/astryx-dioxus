use super::ScrollAxisState;
use crate::ScrollAxis;

pub(super) const TOLERANCE: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PhysicalAxis {
    X,
    Y,
}

impl PhysicalAxis {
    pub(super) fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct AxisMapping {
    pub(super) physical: PhysicalAxis,
    pub(super) is_requested: bool,
    pub(super) is_reversed: bool,
}

pub(super) fn logical_axes(axis: ScrollAxis, writing_mode: &str, is_rtl: bool) -> [AxisMapping; 2] {
    let [inline, block] =
        if writing_mode.starts_with("vertical") || writing_mode.starts_with("sideways") {
            [PhysicalAxis::Y, PhysicalAxis::X]
        } else {
            [PhysicalAxis::X, PhysicalAxis::Y]
        };
    [
        AxisMapping {
            physical: inline,
            is_requested: axis != ScrollAxis::Block,
            is_reversed: if writing_mode == "sideways-lr" {
                !is_rtl
            } else {
                is_rtl
            },
        },
        AxisMapping {
            physical: block,
            is_requested: axis != ScrollAxis::Inline,
            is_reversed: writing_mode.ends_with("-rl"),
        },
    ]
}

pub(super) fn overflow_policy(
    axes: [AxisMapping; 2],
    ranges: [f64; 2],
    has_sticky_boundary: bool,
) -> [&'static str; 2] {
    let overflows = axes.map(|axis| axis.is_requested && ranges[axis.physical.index()] > TOLERANCE);
    if !has_sticky_boundary && !overflows.into_iter().any(|overflows| overflows) {
        return ["clip"; 2];
    }
    let mut overflow = ["hidden"; 2];
    for (axis, is_overflowing) in axes.into_iter().zip(overflows) {
        if if has_sticky_boundary {
            axis.is_requested
        } else {
            is_overflowing
        } {
            overflow[axis.physical.index()] = "auto";
        }
    }
    overflow
}

pub(super) fn logical_state(
    axis: AxisMapping,
    range: f64,
    offset: f64,
    can_scroll: bool,
) -> ScrollAxisState {
    if !axis.is_requested || !can_scroll || range <= TOLERANCE {
        return ScrollAxisState::default();
    }
    let logical_offset = if axis.is_reversed { -offset } else { offset };
    ScrollAxisState {
        is_scrollable: true,
        at_start: logical_offset <= TOLERANCE,
        at_end: logical_offset >= range - TOLERANCE,
    }
}

#[cfg(test)]
mod tests {
    use super::{PhysicalAxis, logical_axes, logical_state, overflow_policy};
    use crate::{ScrollAxis, ScrollAxisState};

    #[test]
    fn effective_edges_follow_logical_direction_and_computed_overflow() {
        for (mode, physical, rtl_reverses_inline, is_block_reversed) in [
            ("horizontal-tb", PhysicalAxis::X, true, false),
            ("vertical-rl", PhysicalAxis::Y, true, true),
            ("vertical-lr", PhysicalAxis::Y, true, false),
            ("sideways-rl", PhysicalAxis::Y, true, true),
            ("sideways-lr", PhysicalAxis::Y, false, false),
        ] {
            for is_rtl in [false, true] {
                let [inline, block] = logical_axes(ScrollAxis::Both, mode, is_rtl);
                assert_eq!(inline.physical, physical);
                assert_ne!(inline.physical, block.physical);
                for (axis, is_reversed) in [
                    (inline, is_rtl == rtl_reverses_inline),
                    (block, is_block_reversed),
                ] {
                    let sign = if is_reversed { -1.0 } else { 1.0 };
                    let state = |offset| logical_state(axis, 20.0, sign * offset, true);
                    assert_eq!(state(1.0), [true, true, false].into());
                    assert_eq!(state(1.25), [true, false, false].into());
                    assert_eq!(state(18.75), [true, false, false].into());
                    assert_eq!(state(19.0), [true, false, true].into());
                    assert_eq!(
                        logical_state(axis, 1.0, 0.0, true),
                        ScrollAxisState::default()
                    );
                    assert_eq!(
                        logical_state(axis, 20.0, 0.0, false),
                        ScrollAxisState::default()
                    );
                }
            }
        }
    }

    #[test]
    fn sticky_boundary_and_clipping_do_not_create_extra_scroll_axes() {
        let axes = logical_axes(ScrollAxis::Block, "horizontal-tb", false);
        assert_eq!(overflow_policy(axes, [100.0, 1.0], false), ["clip", "clip"]);
        assert_eq!(
            overflow_policy(axes, [100.0, 1.0], true),
            ["hidden", "auto"]
        );
        assert_eq!(
            overflow_policy(axes, [100.0, 2.0], false),
            ["hidden", "auto"]
        );
        assert_eq!(
            logical_state(axes[0], 100.0, 0.0, true),
            ScrollAxisState::default()
        );
    }
}
