use super::MenuPressPointerType;

const CONTENT_TOUCH_DELAY_MS: i32 = 150;
const TRIGGER_DRIFT_PX: f64 = 13.0;
const HANDOFF_PX: f64 = 10.0;
const SETTLE_MS: f64 = 300.0;
const EDGE_PX: f64 = 24.0;

#[derive(Clone, Copy)]
pub(super) struct Point {
    pub(super) x: f64,
    pub(super) y: f64,
}

#[derive(Clone, Copy)]
pub(super) enum Phase {
    Pending,
    Open { opened_at: f64, handoff: Handoff },
    Tracking,
    Closed,
    Withdrawn { allows_tap: bool },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    Menu,
    Trigger,
}

pub(super) enum ReleaseTarget<Row> {
    Row(Row),
    Surface,
    Outside,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Release<Row> {
    Tap,
    Activate(Row),
    Dismiss,
    Guard { allows_trigger_click: bool },
}

#[derive(Clone, Copy)]
pub(super) enum Handoff {
    MenuEntry,
    Movement(Option<Point>),
}

pub(super) fn trigger_delay(
    pointer: MenuPressPointerType,
    override_ms: Option<u32>,
    is_in_scroll_view: impl FnOnce() -> bool,
) -> i32 {
    if pointer == MenuPressPointerType::Mouse {
        return 0;
    }
    override_ms.map_or_else(
        || {
            if is_in_scroll_view() {
                CONTENT_TOUCH_DELAY_MS
            } else {
                0
            }
        },
        |delay| delay.min(i32::MAX as u32) as i32,
    )
}

impl Handoff {
    pub(super) fn new(pointer: MenuPressPointerType, override_ms: Option<u32>) -> Self {
        if pointer != MenuPressPointerType::Mouse && override_ms.is_none() {
            Self::Movement(None)
        } else {
            Self::MenuEntry
        }
    }

    pub(super) fn can_track(&mut self, point: Point, is_in_menu: bool) -> bool {
        match self {
            Self::MenuEntry => is_in_menu,
            Self::Movement(start) => {
                let from = start.get_or_insert(point);
                (point.x - from.x).hypot(point.y - from.y) >= HANDOFF_PX
            }
        }
    }
}

impl Phase {
    pub(super) fn release<Row>(
        self,
        now: f64,
        pointer: MenuPressPointerType,
        origin: Origin,
        target: ReleaseTarget<Row>,
    ) -> Release<Row> {
        if self.allows_tap() {
            return Release::Tap;
        }
        if self.can_pick(now) {
            match target {
                ReleaseTarget::Row(row) => return Release::Activate(row),
                ReleaseTarget::Outside if pointer == MenuPressPointerType::Mouse => {
                    return Release::Dismiss;
                }
                _ => {}
            }
        }
        Release::Guard {
            allows_trigger_click: origin == Origin::Trigger
                && !matches!(self, Self::Withdrawn { .. }),
        }
    }

    fn can_pick(self, now: f64) -> bool {
        match self {
            Self::Tracking => true,
            Self::Open {
                opened_at,
                handoff: Handoff::MenuEntry,
            } => now - opened_at >= SETTLE_MS,
            _ => false,
        }
    }

    fn allows_tap(self) -> bool {
        matches!(self, Self::Pending | Self::Withdrawn { allows_tap: true })
    }
}

pub(super) fn exceeds_drift(start: Point, point: Point) -> bool {
    (point.x - start.x).abs() > TRIGGER_DRIFT_PX || (point.y - start.y).abs() > TRIGGER_DRIFT_PX
}

pub(super) fn edge_direction(y: f64, top: f64, bottom: f64, height: f64) -> i8 {
    if height == 0.0 || height.is_nan() {
        0
    } else if y <= top + EDGE_PX {
        -1
    } else if y >= bottom - EDGE_PX {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::super::MenuPressPointerType;
    use super::{
        Handoff, Origin, Phase, Point, Release, ReleaseTarget, edge_direction, exceeds_drift,
        trigger_delay,
    };

    #[test]
    fn delays_only_fingers_by_default_in_scrollable_content() {
        assert_eq!(
            trigger_delay(MenuPressPointerType::Mouse, Some(525), || unreachable!()),
            0
        );
        for pointer in [MenuPressPointerType::Touch, MenuPressPointerType::Pen] {
            assert_eq!(trigger_delay(pointer, None, || true), 150);
            assert_eq!(trigger_delay(pointer, None, || false), 0);
            assert_eq!(trigger_delay(pointer, Some(0), || unreachable!()), 0);
            assert_eq!(trigger_delay(pointer, Some(525), || unreachable!()), 525);
            assert_eq!(
                trigger_delay(pointer, Some(u32::MAX), || unreachable!()),
                i32::MAX
            );
        }
    }

    #[test]
    fn movement_uses_axis_drift_then_distance_from_first_post_open_sample() {
        let point = Point { x: 7.0, y: 12.0 };
        assert!(!exceeds_drift(Point { x: -6.0, y: 25.0 }, point));
        assert!(exceeds_drift(Point { x: -7.0, y: 12.0 }, point));
        let mut handoff = Handoff::new(MenuPressPointerType::Pen, None);
        assert!(!handoff.can_track(point, true));
        assert!(!handoff.can_track(Point { x: 16.0, ..point }, true));
        assert!(handoff.can_track(Point { x: 13.0, y: 20.0 }, false));
        assert!(
            !Phase::Open {
                opened_at: 0.0,
                handoff
            }
            .can_pick(900.0)
        );
    }

    #[test]
    fn release_settle_and_withdrawal_do_not_confuse_tap_with_pick() {
        let mut handoff = Handoff::new(MenuPressPointerType::Touch, Some(0));
        let point = Point { x: 0.0, y: 0.0 };
        assert!(!handoff.can_track(point, false));
        assert!(handoff.can_track(point, true));
        let phase = Phase::Open {
            opened_at: 150.0,
            handoff,
        };
        assert!(!phase.can_pick(449.0));
        assert!(phase.can_pick(450.0));
        assert!(Phase::Tracking.can_pick(0.0));
        assert!(Phase::Pending.allows_tap());
        assert!(!Phase::Closed.allows_tap());
        assert!(Phase::Withdrawn { allows_tap: true }.allows_tap());
        assert!(!Phase::Withdrawn { allows_tap: false }.allows_tap());
    }

    #[test]
    fn release_prefers_the_hit_row_and_passes_only_the_appropriate_clicks() {
        for pointer in [
            MenuPressPointerType::Mouse,
            MenuPressPointerType::Touch,
            MenuPressPointerType::Pen,
        ] {
            let release =
                |phase: Phase, origin, target| phase.release(0.0, pointer, origin, target);
            assert_eq!(
                release(
                    Phase::Tracking,
                    Origin::Menu,
                    ReleaseTarget::Row("release row")
                ),
                Release::Activate("release row")
            );
            assert_eq!(
                release(Phase::Tracking, Origin::Menu, ReleaseTarget::Outside),
                if pointer == MenuPressPointerType::Mouse {
                    Release::Dismiss
                } else {
                    Release::Guard {
                        allows_trigger_click: false,
                    }
                }
            );
            assert_eq!(
                release(Phase::Tracking, Origin::Menu, ReleaseTarget::Surface),
                Release::Guard {
                    allows_trigger_click: false
                }
            );
            assert_eq!(
                release(Phase::Closed, Origin::Trigger, ReleaseTarget::Surface),
                Release::Guard {
                    allows_trigger_click: true
                }
            );
            assert_eq!(
                release(
                    Phase::Pending,
                    Origin::Trigger,
                    ReleaseTarget::Row("early tap")
                ),
                Release::Tap
            );
            assert_eq!(
                release(
                    Phase::Withdrawn { allows_tap: false },
                    Origin::Trigger,
                    ReleaseTarget::Surface
                ),
                Release::Guard {
                    allows_trigger_click: false
                }
            );
        }
    }

    #[test]
    fn scrolling_starts_at_the_inclusive_edge_bands() {
        assert_eq!(edge_direction(44.0, 20.0, 120.0, 100.0), -1);
        assert_eq!(edge_direction(45.0, 20.0, 120.0, 100.0), 0);
        assert_eq!(edge_direction(95.0, 20.0, 120.0, 100.0), 0);
        assert_eq!(edge_direction(96.0, 20.0, 120.0, 100.0), 1);
        assert_eq!(edge_direction(96.0, 20.0, 120.0, 0.0), 0);
    }
}
