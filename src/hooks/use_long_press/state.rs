use super::{DEFAULT_MOVE_CANCEL_PX, LongPressPoint, UseLongPressOptions};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Configuration {
    pub(super) is_disabled: bool,
    pub(super) delay_ms: i32,
    pub(super) tolerance: f64,
}

impl From<UseLongPressOptions> for Configuration {
    fn from(options: UseLongPressOptions) -> Self {
        let tolerance = options.move_cancel_px;
        Self {
            is_disabled: options.disabled,
            delay_ms: options.delay_ms.min(i32::MAX as u32) as i32,
            tolerance: if tolerance.is_finite() && tolerance >= 0.0 {
                tolerance
            } else {
                DEFAULT_MOVE_CANCEL_PX
            },
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Contact {
    pub(super) id: i32,
    pub(super) point: LongPressPoint,
}

pub(super) struct Hold {
    pub(super) contact: Contact,
    deadline: Option<f64>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Action {
    Keep,
    Cancel,
    Report,
}

impl Hold {
    pub(super) fn new(contact: Contact, start: Option<f64>, delay_ms: i32) -> Self {
        Self {
            contact,
            deadline: start.map(|start| start + f64::from(delay_ms)),
        }
    }

    pub(super) fn remaining_ms(&self, now: f64, delay_ms: i32) -> i32 {
        self.deadline.map_or(delay_ms, |deadline| {
            (deadline - now).clamp(0.0, f64::from(delay_ms)).ceil() as i32
        })
    }

    pub(super) fn should_yield_timer(&self, now: f64) -> bool {
        self.deadline.is_some_and(|deadline| now > deadline)
    }

    pub(super) fn on_move(
        &self,
        contact: Option<Contact>,
        time: Option<f64>,
        tolerance: f64,
    ) -> Action {
        let should_cancel = contact.is_none_or(|contact| {
            contact.id != self.contact.id
                || (contact.point.x - self.contact.point.x).abs() > tolerance
                || (contact.point.y - self.contact.point.y).abs() > tolerance
        });
        self.settle(time, should_cancel)
    }

    pub(super) fn on_interrupt(&self, is_relevant: bool, time: Option<f64>) -> Action {
        if is_relevant {
            self.settle(time, true)
        } else {
            Action::Keep
        }
    }

    fn settle(&self, time: Option<f64>, should_cancel: bool) -> Action {
        if self
            .deadline
            .zip(time)
            .is_some_and(|(deadline, time)| time >= deadline)
        {
            Action::Report
        } else if should_cancel {
            Action::Cancel
        } else {
            Action::Keep
        }
    }
}

pub(super) fn event_time(stamp: f64, now: f64, epoch_now: f64) -> Option<f64> {
    if !stamp.is_finite() || stamp <= 0.0 {
        return None;
    }
    let epoch_delta = epoch_now - stamp;
    Some(if epoch_delta.abs() < (now - stamp).abs() {
        now - epoch_delta
    } else {
        stamp
    })
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::{
        Action, Configuration, Contact, Hold, LongPressPoint, UseLongPressOptions, event_time,
    };

    const START_POINT: LongPressPoint = LongPressPoint { x: 24.0, y: 32.0 };
    const CONTACT: Contact = Contact {
        id: 7,
        point: START_POINT,
    };

    #[test]
    fn movement_is_measured_on_each_axis_from_the_original_contact() {
        let hold = Hold::new(CONTACT, Some(100.0), 500);
        let moved = |dx, dy| {
            Some(Contact {
                point: LongPressPoint {
                    x: 24.0 + dx,
                    y: 32.0 + dy,
                },
                ..CONTACT
            })
        };
        for (dx, dy) in [(10.0, 10.0), (-10.0, -10.0)] {
            assert_eq!(hold.on_move(moved(dx, dy), Some(599.0), 10.0), Action::Keep);
        }
        for (dx, dy) in [(10.1, 0.0), (-10.1, 0.0), (0.0, 10.1), (0.0, -10.1)] {
            assert_eq!(
                hold.on_move(moved(dx, dy), Some(599.0), 10.0),
                Action::Cancel
            );
            assert_eq!(
                hold.on_move(moved(dx, dy), Some(600.0), 10.0),
                Action::Report
            );
        }
        assert_eq!(hold.on_move(None, Some(599.0), 10.0), Action::Cancel);
        assert_eq!(
            hold.on_move(Some(Contact { id: 8, ..CONTACT }), Some(599.0), 10.0),
            Action::Cancel
        );
        assert_eq!(hold.contact.point, START_POINT);
    }

    #[test]
    fn only_relevant_interrupts_can_settle_and_deadline_is_inclusive() {
        let hold = Hold::new(CONTACT, Some(100.0), 500);
        assert_eq!(hold.on_interrupt(false, Some(800.0)), Action::Keep);
        assert_eq!(hold.on_interrupt(true, Some(599.0)), Action::Cancel);
        assert_eq!(hold.on_interrupt(true, Some(600.0)), Action::Report);
        assert_eq!(hold.on_interrupt(true, None), Action::Cancel);
    }

    #[test]
    fn mixed_clock_stamps_preserve_input_age_and_late_timers_yield() {
        let now = 1000.0;
        let epoch = 1_700_000_000_000.0;
        assert_eq!(event_time(699.5, now, epoch), Some(699.5));
        assert_eq!(event_time(epoch - 300.5, now, epoch), Some(699.5));
        for stamp in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(event_time(stamp, now, epoch), None);
        }
        let hold = Hold::new(CONTACT, event_time(epoch - 300.5, now, epoch), 500);
        assert_eq!(hold.remaining_ms(now, 500), 200);
        assert_eq!(hold.remaining_ms(600.0, 500), 500);
        assert_eq!(hold.remaining_ms(1200.0, 500), 0);
        assert!(!hold.should_yield_timer(1199.5));
        assert!(hold.should_yield_timer(1200.0));

        let unknown_start = Hold::new(CONTACT, None, 500);
        assert_eq!(unknown_start.remaining_ms(now, 500), 500);
        assert!(!unknown_start.should_yield_timer(now));
        assert_eq!(unknown_start.on_interrupt(true, Some(now)), Action::Cancel);
    }

    #[test]
    fn configuration_normalizes_browser_limits_without_changing_the_public_options() {
        fn app() -> Element {
            let callback = use_callback(|_: LongPressPoint| ());
            let config = Configuration::from(UseLongPressOptions::new(callback));
            assert!(!config.is_disabled);
            assert_eq!(config.delay_ms, 500);
            assert_eq!(config.tolerance, 10.0);

            for tolerance in [-1.0, f64::NAN, f64::INFINITY] {
                let config = Configuration::from(UseLongPressOptions {
                    disabled: true,
                    delay_ms: u32::MAX,
                    move_cancel_px: tolerance,
                    ..UseLongPressOptions::new(callback)
                });
                assert!(config.is_disabled);
                assert_eq!(config.delay_ms, i32::MAX);
                assert_eq!(config.tolerance, 10.0);
            }
            let config = Configuration::from(UseLongPressOptions {
                delay_ms: 0,
                move_cancel_px: 0.0,
                ..UseLongPressOptions::new(callback)
            });
            assert_eq!(config.delay_ms, 0);
            assert_eq!(config.tolerance, 0.0);
            rsx! { div {} }
        }
        VirtualDom::new(app).rebuild_in_place();
    }
}
