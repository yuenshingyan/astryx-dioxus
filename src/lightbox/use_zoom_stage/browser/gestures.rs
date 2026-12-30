use wasm_bindgen::JsValue;
use web_sys::{Element, PointerEvent};

use crate::gestures::{Point as GesturePoint, VelocityTracker, pointer_input};

use super::super::super::zoom_stage::Point;
use super::dom::{bounds, point, target_element};
use super::{Action, Media, State, protected_target};

pub(super) const TAP_INTERVAL: f64 = 280.0;
pub(super) const SLOP: f64 = 10.0;
const VIDEO_CONTROLS_BAND: f64 = 48.0;

struct Contact {
    id: i32,
    at: Point,
    target: Element,
}

#[derive(Clone, Copy)]
enum Gesture {
    Pending {
        start: Point,
        time: f64,
        is_touch: bool,
        is_photo: bool,
        is_caught: bool,
    },
    Pinch {
        span: f64,
        center: Point,
    },
    Pan {
        last: Point,
        time: f64,
        is_touch: bool,
        velocity: Point,
    },
    Swipe {
        start: Point,
    },
    Dismiss {
        start: Point,
    },
    Ignored {
        is_touch: bool,
    },
}

impl Gesture {
    fn is_touch(self) -> bool {
        match self {
            Self::Pending { is_touch, .. }
            | Self::Pan { is_touch, .. }
            | Self::Ignored { is_touch } => is_touch,
            Self::Swipe { .. } | Self::Dismiss { .. } => true,
            Self::Pinch { .. } => false,
        }
    }
}

struct Tap {
    at: Point,
    time: f64,
}

pub(super) struct Pointers {
    // Preserve contact order when promoting a two-finger pinch to a one-finger pan.
    contacts: Vec<Contact>,
    gesture: Option<Gesture>,
    last_tap: Option<Tap>,
    pub(super) last_touch: f64,
    pub(super) background_down: Option<Point>,
    pub(super) suppress_click: bool,
    dismiss_velocity: VelocityTracker,
}

impl Default for Pointers {
    fn default() -> Self {
        Self {
            contacts: Vec::new(),
            gesture: None,
            last_tap: None,
            last_touch: f64::NEG_INFINITY,
            background_down: None,
            suppress_click: false,
            dismiss_velocity: VelocityTracker::default(),
        }
    }
}

impl Pointers {
    pub(super) fn reset(&mut self) {
        for contact in self.contacts.drain(..) {
            if contact.target.has_pointer_capture(contact.id) {
                let _ = contact.target.release_pointer_capture(contact.id);
            }
        }
        self.gesture = None;
        self.last_tap = None;
        self.background_down = None;
        self.dismiss_velocity = VelocityTracker::default();
    }

    fn track_dismiss(&mut self, event: &PointerEvent, has_history: bool) {
        let input = pointer_input(event.as_ref(), event.pointer_id(), None, has_history);
        for sample in input.history {
            self.dismiss_velocity.add(
                GesturePoint {
                    x: sample.x,
                    y: sample.y,
                },
                sample.time,
            );
        }
        self.dismiss_velocity.add(
            GesturePoint {
                x: input.x,
                y: input.y,
            },
            input.time,
        );
    }

    fn insert(&mut self, contact: Contact) {
        if let Some(previous) = self
            .contacts
            .iter_mut()
            .find(|previous| previous.id == contact.id)
        {
            *previous = contact;
        } else {
            self.contacts.push(contact);
        }
    }

    fn pinch(&self) -> Option<(f64, Point)> {
        let [a, b, ..] = self.contacts.as_slice() else {
            return None;
        };
        Some((b.at.delta_from(a.at).length(), a.at.midpoint(b.at)))
    }

    fn suppress_tap(&mut self) {
        self.suppress_click = true;
        self.last_tap = None;
    }
}

impl State {
    pub(super) fn pointer_down(&mut self, event: &PointerEvent) -> Result<(), JsValue> {
        if event.button() != 0 {
            return Ok(());
        }
        let Some(start) = point(event) else {
            return Ok(());
        };
        let on_media = self.over_media(event, start);
        let is_protected = protected_target(event);
        if self.pointers.contacts.is_empty() {
            self.pointers.background_down = (!on_media && !is_protected).then_some(start);
            self.pointers.suppress_click = false;
            self.pointers.dismiss_velocity = VelocityTracker::default();
            self.pointers.track_dismiss(event, false);
        }
        let Some(target) = target_element(event)
            .filter(|target| !is_protected && self.stage.contains(Some(target)))
        else {
            return Ok(());
        };
        let is_touch = event.pointer_type() == "touch";
        let on_video = on_media && matches!(self.media, Some(Media::Video(_)));
        let is_photo = on_media && matches!(self.media, Some(Media::Image(_)));
        if on_video && let Some(Media::Video(video)) = &self.media {
            let video = bounds(video);
            if !is_touch
                || !self.gallery()
                || start.y >= video.origin.y + video.size.height - VIDEO_CONTROLS_BAND
            {
                return Ok(());
            }
        }
        if !is_touch && !is_photo {
            return Ok(());
        }
        // A fitted photo does not claim a mouse pan. In particular, a mouse
        // click during its touch return must not stop and strand that return.
        if !is_touch && self.core.is_returning() {
            return Ok(());
        }
        let is_caught = is_touch && is_photo && self.core.is_moving();
        self.stop_momentum();
        if is_caught {
            self.pointers.suppress_tap();
        }
        let id = event.pointer_id();
        // Video retains native taps and implicit touch capture.
        if !on_video {
            target.set_pointer_capture(id)?;
        }
        self.pointers.insert(Contact {
            id,
            at: start,
            target,
        });
        self.pointers.gesture = Some(if self.pointers.contacts.len() == 1 {
            Gesture::Pending {
                start,
                time: event.time_stamp(),
                is_touch,
                is_photo,
                is_caught,
            }
        } else if self.pointers.contacts.len() == 2
            && is_touch
            && self.pointers.gesture.is_some_and(Gesture::is_touch)
            && self.zoomable()
            && let Some((span, center)) = self.pointers.pinch()
        {
            self.pose.drag_y = 0.0;
            self.paint();
            self.pointers.suppress_tap();
            Gesture::Pinch { span, center }
        } else {
            self.pointers.suppress_tap();
            Gesture::Ignored { is_touch: false }
        });
        Ok(())
    }

    pub(super) fn pointer_move(&mut self, event: &PointerEvent) {
        let (Some(at), Some(mut gesture)) = (point(event), self.pointers.gesture) else {
            return;
        };
        let Some(contact) = self
            .pointers
            .contacts
            .iter_mut()
            .find(|c| c.id == event.pointer_id())
        else {
            return;
        };
        contact.at = at;
        if self.pointers.contacts.len() == 1 {
            self.pointers.track_dismiss(event, true);
        }
        if let Gesture::Pending {
            start,
            time,
            is_touch,
            is_photo,
            ..
        } = gesture
        {
            let delta = at.delta_from(start);
            if delta.length() < SLOP {
                return;
            }
            self.pointers.suppress_tap();
            let is_horizontal = delta.x.abs() > delta.y.abs();
            gesture = if self.pose.scale > 1.0 && is_photo {
                Gesture::Pan {
                    last: start,
                    time,
                    is_touch,
                    velocity: Point::default(),
                }
            } else if self.pose.scale == 1.0 && is_touch && is_horizontal && self.gallery() {
                Gesture::Swipe { start }
            } else if self.pose.scale == 1.0
                && is_touch
                && !is_horizontal
                && delta.y > 0.0
                && is_photo
            {
                if let Err(error) = self.core.begin_dismiss() {
                    self.pending_error = Some(error);
                    return;
                }
                Gesture::Dismiss { start }
            } else {
                Gesture::Ignored { is_touch }
            };
        }
        self.pointers.gesture = Some(match gesture {
            Gesture::Pinch { span, center } => {
                let Some((next_span, next_center)) = self.pointers.pinch() else {
                    return;
                };
                self.zoom_at(
                    self.pose.scale * next_span / span.max(1.0),
                    center,
                    next_center,
                );
                Gesture::Pinch {
                    span: next_span,
                    center: next_center,
                }
            }
            Gesture::Pan {
                last,
                time,
                is_touch,
                velocity,
            } => {
                let delta = at.delta_from(last);
                let elapsed = (event.time_stamp() - time).max(1.0);
                self.pan_by(delta.x, delta.y);
                let velocity = Point::new(
                    0.65 * (delta.x / elapsed).clamp(-3.0, 3.0) + 0.35 * velocity.x,
                    0.65 * (delta.y / elapsed).clamp(-3.0, 3.0) + 0.35 * velocity.y,
                );
                Gesture::Pan {
                    last: at,
                    time: event.time_stamp(),
                    is_touch,
                    velocity,
                }
            }
            Gesture::Dismiss { start } => {
                self.pose.drag_y = (at.y - start.y).max(0.0);
                self.paint();
                gesture
            }
            _ => gesture,
        });
    }

    pub(super) fn pointer_end(&mut self, event: &PointerEvent) -> Option<Action> {
        let index = self
            .pointers
            .contacts
            .iter()
            .position(|c| c.id == event.pointer_id())?;
        self.pointers.contacts.remove(index);
        let ended = self.pointers.gesture.take()?;
        let is_dismiss = matches!(ended, Gesture::Dismiss { .. });
        if event.type_() == "pointerup" && point(event).is_some() {
            self.pointers.track_dismiss(event, false);
        }
        // A remaining finger may continue panning, but not swipe or dismiss.
        self.pointers.gesture =
            (!self.pointers.contacts.is_empty()).then_some(Gesture::Ignored { is_touch: false });
        let action = if event.type_() == "pointerup" {
            self.pointer_up(event, ended)
        } else {
            self.pointers.background_down = None;
            self.pointers.last_tap = None;
            if is_dismiss {
                self.release_dismiss(event, false);
            } else if let Gesture::Pending {
                is_caught: true,
                start,
                ..
            } = ended
                && let Err(error) = self.core.release_caught(start)
            {
                self.pending_error = Some(error);
            }
            None
        };
        if self.pose.drag_y != 0.0 {
            self.pose.drag_y = 0.0;
            if !is_dismiss {
                self.paint();
            }
        }
        action
    }

    fn release_dismiss(&mut self, event: &PointerEvent, is_committed: bool) {
        let velocity = self
            .pointers
            .dismiss_velocity
            .velocity(Some(event.time_stamp()));
        if let Err(error) = self.core.release_dismiss(
            Point::new(velocity.x, velocity.y),
            is_committed,
            self.dismiss_completed.clone(),
        ) {
            self.pending_error = Some(error);
        }
    }

    fn pointer_up(&mut self, event: &PointerEvent, ended: Gesture) -> Option<Action> {
        let time = event.time_stamp();
        if event.pointer_type() == "touch" {
            self.pointers.last_touch = time;
        }
        let at = point(event)?;
        match ended {
            Gesture::Pending {
                is_caught: true, ..
            } => {
                if let Err(error) = self.core.release_caught(at) {
                    self.pending_error = Some(error);
                }
            }
            Gesture::Pinch { .. } if self.pose.scale > 1.0 => {
                if let Some(contact) = self.pointers.contacts.first() {
                    self.pointers.gesture = Some(Gesture::Pan {
                        last: contact.at,
                        time,
                        is_touch: true,
                        velocity: Point::default(),
                    });
                }
            }
            Gesture::Pending {
                is_touch: true,
                is_photo: true,
                ..
            } if self.zoomable() && !self.pointers.suppress_click => {
                if self.pointers.last_tap.as_ref().is_some_and(|tap| {
                    time - tap.time < TAP_INTERVAL && at.delta_from(tap.at).length() < 28.0
                }) {
                    self.toggle_zoom(at, true);
                    self.pointers.suppress_tap();
                } else {
                    self.pointers.last_tap = Some(Tap { at, time });
                }
            }
            Gesture::Pan {
                time: last,
                is_touch: true,
                velocity,
                ..
            } if time - last < 85.0 => {
                self.start_momentum(velocity);
            }
            Gesture::Swipe { start } => {
                let delta = at.delta_from(start);
                if delta.x.abs() >= 42.0 && delta.x.abs() > delta.y.abs() {
                    return Some(self.navigate(delta.x < 0.0));
                }
            }
            Gesture::Dismiss { start } => {
                // Keep the established release threshold; only its motion changes.
                let is_committed =
                    at.y - start.y >= (bounds(&self.stage).size.height / 4.0).min(100.0);
                self.release_dismiss(event, is_committed);
            }
            _ => {}
        }
        None
    }
}
