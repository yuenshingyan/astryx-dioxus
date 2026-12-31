//! Clock-free keyboard guide from Astryx `keyboard/keyboardModel.ts`.
//! See `THIRD_PARTY_NOTICES.md`.

use crate::motion::android::keyboard::{
    HIDE_AFTER_BLUR_MS, HIDE_CURVE, HIDE_MS, HIDE_REPORT_LAG_MS, SHOW_CURVE, SHOW_MS,
    SHOW_REPORT_LAG_MS,
};
use crate::motion::bezier::cubic_bezier;

const EPSILON: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyboardProfile {
    Chromium,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeyboardCurve {
    pub(crate) duration_ms: f64,
    pub(crate) points: [f64; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyboardTransitionKind {
    Show,
    Hide,
    Change,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeyboardTransition {
    pub(crate) kind: KeyboardTransitionKind,
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) start: f64,
    pub(crate) velocity: f64,
    pub(crate) is_animated: bool,
    pub(crate) is_predicted: bool,
    pub(crate) curve: Option<KeyboardCurve>,
}

pub(crate) struct KeyboardModel {
    transition: KeyboardTransition,
    shown_inset: f64,
}

impl KeyboardModel {
    pub(crate) fn new(initial_inset: f64) -> Self {
        let initial_inset = if initial_inset.is_finite() {
            initial_inset.max(0.0)
        } else {
            0.0
        };
        Self {
            transition: KeyboardTransition {
                kind: KeyboardTransitionKind::Change,
                from: initial_inset,
                to: initial_inset,
                start: f64::NEG_INFINITY,
                velocity: 0.0,
                is_animated: false,
                is_predicted: false,
                curve: None,
            },
            shown_inset: initial_inset,
        }
    }

    pub(crate) fn inset(&self) -> f64 {
        self.transition.to
    }

    pub(crate) fn transition(&self) -> KeyboardTransition {
        self.transition
    }

    fn length(&self) -> f64 {
        self.transition.curve.map_or(0.0, |curve| curve.duration_ms)
    }

    fn value(&self, seconds: f64) -> f64 {
        let transition = self.transition;
        let Some(curve) = transition.curve else {
            return transition.to;
        };
        let progress = (seconds / (curve.duration_ms / 1000.0)).clamp(0.0, 1.0);
        transition.from + (transition.to - transition.from) * cubic_bezier(curve.points)(progress)
    }

    pub(crate) fn presentation(&self, time: f64) -> f64 {
        if time < self.transition.start {
            return self.transition.from;
        }
        if self.transition.curve.is_none() || time >= self.transition.start + self.length() {
            return self.transition.to;
        }
        self.value((time - self.transition.start) / 1000.0)
    }

    pub(crate) fn velocity(&self, time: f64) -> f64 {
        if time <= self.transition.start {
            return self.transition.velocity;
        }
        if self.transition.curve.is_none() || time >= self.transition.start + self.length() {
            return 0.0;
        }
        let seconds = (time - self.transition.start) / 1000.0;
        let a = (seconds - 0.001).max(0.0);
        let b = (seconds + 0.001).min(self.length() / 1000.0);
        (self.value(b) - self.value(a)) / (b - a)
    }

    fn begin(
        &mut self,
        kind: KeyboardTransitionKind,
        to: f64,
        start: f64,
        is_animated: bool,
        is_predicted: bool,
    ) -> KeyboardTransition {
        let start = start.max(self.transition.start);
        let from = self.presentation(start);
        let velocity = if is_animated {
            self.velocity(start)
        } else {
            0.0
        };
        let curve = is_animated.then_some(if to > from {
            KeyboardCurve {
                duration_ms: SHOW_MS,
                points: SHOW_CURVE,
            }
        } else {
            KeyboardCurve {
                duration_ms: HIDE_MS,
                points: HIDE_CURVE,
            }
        });
        self.transition = KeyboardTransition {
            kind,
            from,
            to,
            start,
            velocity,
            is_animated,
            is_predicted,
            curve,
        };
        if to > EPSILON {
            self.shown_inset = to;
        }
        self.transition
    }

    pub(crate) fn report(&mut self, inset: Option<f64>, time: f64) -> Option<KeyboardTransition> {
        let inset = inset.filter(|inset| inset.is_finite())?.max(0.0);
        let target = self.inset();
        if (inset - target).abs() < EPSILON {
            self.transition.is_predicted = false;
            return None;
        }
        if inset <= EPSILON {
            return Some(self.begin(
                KeyboardTransitionKind::Hide,
                0.0,
                time - HIDE_REPORT_LAG_MS,
                true,
                false,
            ));
        }
        if target <= EPSILON {
            let is_predicted = self.shown_inset > inset + EPSILON;
            return Some(self.begin(
                KeyboardTransitionKind::Show,
                if is_predicted {
                    self.shown_inset
                } else {
                    inset
                },
                time - SHOW_REPORT_LAG_MS,
                true,
                is_predicted,
            ));
        }
        Some(self.begin(KeyboardTransitionKind::Change, inset, time, false, false))
    }

    pub(crate) fn blurred(&mut self, time: f64) -> Option<KeyboardTransition> {
        if self.inset() <= EPSILON {
            return None;
        }
        Some(self.begin(
            KeyboardTransitionKind::Hide,
            0.0,
            time + HIDE_AFTER_BLUR_MS,
            true,
            true,
        ))
    }

    pub(crate) fn focused(&mut self, time: f64) -> Option<KeyboardTransition> {
        if self.transition.kind != KeyboardTransitionKind::Hide || !self.transition.is_predicted {
            return None;
        }
        Some(self.begin(
            KeyboardTransitionKind::Show,
            self.shown_inset,
            time.max(self.transition.start),
            true,
            true,
        ))
    }

    pub(crate) fn verify(&mut self, inset: Option<f64>, time: f64) -> Option<KeyboardTransition> {
        let inset = inset.filter(|inset| inset.is_finite())?.max(0.0);
        if !self.transition.is_predicted || time < self.transition.start + self.length() {
            return None;
        }
        if (inset - self.inset()).abs() < EPSILON {
            self.transition.is_predicted = false;
            return None;
        }
        Some(self.begin(
            if inset > self.inset() {
                KeyboardTransitionKind::Show
            } else {
                KeyboardTransitionKind::Hide
            },
            inset,
            time,
            true,
            false,
        ))
    }
}
