// Copyright (c) Meta Platforms, Inc. and affiliates.

use std::collections::BTreeSet;

use crate::motion::uikit::gestures::PAN_HYSTERESIS;

use super::geometry::centroid;
use super::gesture_recognizer::{NativeTouchBehavior, is_transition_allowed};
use super::types::{
    GestureState, GestureTouch, PanGestureAxis, PanGestureEvent, PanGestureState, Point,
};
use super::velocity_tracker::VelocityTracker;

/// Only the pan-factory configuration is carried here; this is not a recognizer SDK.
pub(crate) struct PanGestureRecognizer {
    pub(crate) state: GestureState,
    pub(crate) is_enabled: bool,
    pub(crate) touches: Vec<GestureTouch>,
    pub(crate) seen_touch_ids: BTreeSet<i32>,
    axis: Option<PanGestureAxis>,
    origin: Point,
    adjust: Point,
    raw: Point,
    offset: Point,
    tracker: VelocityTracker,
    release_time: Option<f64>,
}

impl PanGestureRecognizer {
    pub(crate) fn new(axis: Option<PanGestureAxis>) -> Self {
        Self {
            state: GestureState::Possible,
            is_enabled: true,
            touches: Vec::new(),
            seen_touch_ids: BTreeSet::new(),
            axis,
            origin: Point::default(),
            adjust: Point::default(),
            raw: Point::default(),
            offset: Point::default(),
            tracker: VelocityTracker::default(),
            release_time: None,
        }
    }

    pub(crate) fn native_touch_behavior(&self) -> NativeTouchBehavior {
        NativeTouchBehavior {
            pan_x: self.axis == Some(PanGestureAxis::Y),
            pan_y: self.axis == Some(PanGestureAxis::X),
            pinch_zoom: true,
        }
    }

    pub(crate) fn wants_touch(&self, touch: &GestureTouch) -> bool {
        self.is_enabled
            && !self.state.is_terminal()
            && self
                .touches
                .iter()
                .all(|existing| existing.pointer_kind == touch.pointer_kind)
    }

    pub(crate) fn began(&mut self, touches: Vec<GestureTouch>, time: f64) {
        let before = centroid(self.touches.iter());
        let is_first = self.touches.is_empty();
        for touch in touches {
            self.seen_touch_ids.insert(touch.input.id);
            self.touches.push(touch);
        }
        let after = centroid(self.touches.iter());
        if is_first {
            self.origin = after;
            self.adjust = Point::default();
            self.raw = Point::default();
            self.offset = Point::default();
            self.tracker = VelocityTracker::default();
            self.tracker.add(after, time);
        } else {
            self.adjust.x += before.x - after.x;
            self.adjust.y += before.y - after.y;
        }
    }

    pub(crate) fn update(&mut self, touches: &[GestureTouch]) -> bool {
        let mut has_own = false;
        for touch in touches {
            if let Some(existing) = self
                .touches
                .iter_mut()
                .find(|existing| existing.input.id == touch.input.id)
            {
                *existing = touch.clone();
                has_own = true;
            }
        }
        has_own
    }

    pub(crate) fn moved(&mut self, time: f64) -> Option<GestureState> {
        if self.state.is_terminal() {
            return None;
        }
        let current = centroid(self.touches.iter());
        let virtual_position = Point {
            x: current.x + self.adjust.x,
            y: current.y + self.adjust.y,
        };
        // Coalesced history is not fed into UIKit's once-per-event filter.
        self.tracker.add(virtual_position, time);
        self.raw = Point {
            x: virtual_position.x - self.origin.x,
            y: virtual_position.y - self.origin.y,
        };
        if self.state.is_active() {
            return Some(GestureState::Changed);
        }
        if self.raw.x.abs().max(self.raw.y.abs()) < PAN_HYSTERESIS {
            return None;
        }
        let is_allowed = match self.axis {
            None => true,
            Some(PanGestureAxis::X) => self.raw.x.abs() > self.raw.y.abs(),
            Some(PanGestureAxis::Y) => self.raw.y.abs() > self.raw.x.abs(),
        };
        if !is_allowed {
            return Some(GestureState::Failed);
        }
        self.offset = Point {
            x: -self.raw.x.signum() * self.raw.x.abs().min(PAN_HYSTERESIS),
            y: -self.raw.y.signum() * self.raw.y.abs().min(PAN_HYSTERESIS),
        };
        Some(GestureState::Began)
    }

    pub(crate) fn ended(&mut self, ids: &[i32], time: f64) -> Option<GestureState> {
        if self.state.is_terminal() {
            return None;
        }
        let remaining = self
            .touches
            .iter()
            .filter(|touch| !ids.contains(&touch.input.id))
            .count();
        if remaining == 0 {
            if self.state.is_active() {
                // The lift's coordinates never enter translation or the filter.
                self.release_time = Some(time);
                return Some(GestureState::Ended);
            }
            return Some(GestureState::Failed);
        }
        let before = centroid(self.touches.iter());
        let after = centroid(
            self.touches
                .iter()
                .filter(|touch| !ids.contains(&touch.input.id)),
        );
        self.adjust.x += before.x - after.x;
        self.adjust.y += before.y - after.y;
        None
    }

    pub(crate) fn remove_touches(&mut self, ids: &[i32]) {
        self.touches.retain(|touch| !ids.contains(&touch.input.id));
    }

    pub(crate) fn apply(&mut self, next: GestureState) -> bool {
        if !is_transition_allowed(self.state, next) {
            return false;
        }
        self.state = next;
        true
    }

    pub(crate) fn event(&self) -> Option<PanGestureEvent> {
        let state = match self.state {
            GestureState::Began => PanGestureState::Began,
            GestureState::Changed => PanGestureState::Changed,
            GestureState::Ended => PanGestureState::Ended,
            GestureState::Cancelled => PanGestureState::Cancelled,
            GestureState::Possible | GestureState::Failed => return None,
        };
        Some(PanGestureEvent {
            state,
            translation: self.along(Point {
                x: self.raw.x + self.offset.x,
                y: self.raw.y + self.offset.y,
            }),
            velocity: if state == PanGestureState::Cancelled {
                Point::default()
            } else {
                self.along(self.tracker.velocity(self.release_time))
            },
        })
    }

    pub(crate) fn reset(&mut self) {
        let is_enabled = self.is_enabled;
        *self = Self::new(self.axis);
        self.is_enabled = is_enabled;
    }

    fn along(&self, point: Point) -> Point {
        match self.axis {
            Some(PanGestureAxis::X) => Point { x: point.x, y: 0.0 },
            Some(PanGestureAxis::Y) => Point { x: 0.0, y: point.y },
            None => point,
        }
    }
}
