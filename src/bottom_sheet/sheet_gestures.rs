use std::cell::{Cell, RefCell};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Event, PointerEvent};

use super::host::{Motion, Sheet, bounds, closest, event_element, number, property};
use super::panel::{allows_scroll, viewport_height};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription};

#[derive(Clone, Default, PartialEq, Eq)]
enum Stop {
    #[default]
    Expanded,
    Detent(String),
    Close,
}

struct Detent {
    stop: Stop,
    height: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Handle(i32),
    Body,
}

#[derive(Clone, Copy)]
struct Drag {
    source: Source,
    start: f64,
    last: f64,
    time: f64,
    velocity: f64,
    height: f64,
    visible: f64,
    is_touch: bool,
}

/// The remaining move, measured without first returning to the resting detent.
#[derive(Clone, Copy)]
pub(super) struct DragExit {
    pub(super) distance: f64,
    pub(super) velocity: f64,
    pub(super) translation: f64,
}

struct Touch {
    id: f64,
    x: f64,
    y: f64,
    scrollers: Vec<Element>,
    edge: Option<Edge>,
}

#[derive(Clone, Copy)]
struct Edge {
    direction: f64,
    y: f64,
}

struct TouchPoint {
    id: f64,
    x: f64,
    y: f64,
}

#[derive(Default)]
pub(super) struct Gestures {
    stop: RefCell<Stop>,
    full_height: Cell<f64>,
    stops: RefCell<Vec<Detent>>,
    drag: Cell<Option<Drag>>,
    touch: RefCell<Option<Touch>>,
    settling: RefCell<Option<Motion>>,
    dismissal: Cell<Option<DragExit>>,
}

impl Gestures {
    fn shown_height(&self) -> f64 {
        let stop = self.stop.borrow();
        self.stops
            .borrow()
            .iter()
            .find(|point| point.stop == *stop)
            .map_or(self.full_height.get(), |point| point.height)
    }

    fn lowest_height(&self) -> f64 {
        self.stops
            .borrow()
            .last()
            .map_or(self.full_height.get(), |point| point.height)
    }

    fn is_peek(&self, height: f64) -> bool {
        height <= self.full_height.get() / 4.0
    }

    pub(super) fn is_expanded(&self) -> bool {
        *self.stop.borrow() == Stop::Expanded
            && self
                .drag
                .get()
                .is_none_or(|drag| drag.visible == self.full_height.get())
    }

    fn update_scrim(&self, sheet: &Sheet, height: f64) {
        let stops = self.stops.borrow();
        let working = stops
            .iter()
            .rfind(|point| !self.is_peek(point.height))
            .map_or(self.full_height.get(), |point| point.height);
        let peek = stops
            .iter()
            .rfind(|point| self.is_peek(point.height))
            .map(|point| point.height);
        let bottom = peek.unwrap_or_default();
        let progress = if working > bottom {
            ((working - height) / (working - bottom)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        sheet.update_scrim(1.0 - progress * if peek.is_some() { 0.7 } else { 1.0 });
    }

    fn render(&self, sheet: &Sheet) {
        let height = self.shown_height();
        let style = sheet.panel.element.style();
        if *self.stop.borrow() == Stop::Expanded {
            let _ = style.remove_property("--_sheet-detent");
            let _ = style.remove_property("translate");
        } else if self.is_peek(height) {
            let _ = style.set_property("--_sheet-detent", &format!("{}px", self.full_height.get()));
            let _ = style.set_property(
                "translate",
                &format!("0 {}px", self.full_height.get() - height),
            );
        } else {
            let _ = style.set_property("--_sheet-detent", &format!("{height}px"));
            let _ = style.remove_property("translate");
        }
        self.update_scrim(sheet, height);
        sheet.panel.update_keyboard(sheet);
    }

    pub(super) fn measure(&self, sheet: &Sheet) {
        if sheet.presentation().is_none()
            || self.drag.get().is_some()
            || self.dismissal.get().is_some()
            || sheet.is_exiting()
        {
            return;
        }
        // Measure the unsnapped CSS budget, not the currently visible detent.
        let _ = sheet
            .panel
            .element
            .style()
            .remove_property("--_sheet-detent");
        let full = f64::from(sheet.panel.element.offset_height());
        self.full_height.set(full);
        if full == 0.0 {
            return;
        }
        let viewport = viewport_height(&sheet.view);
        let points = sheet
            .root
            .get_attribute("data-snap-points")
            .unwrap_or_default();
        let stops = detents(&points, full, viewport);
        let mut stop = self.stop.borrow_mut();
        if !stops.iter().any(|point| point.stop == *stop) {
            *stop = Stop::Expanded;
        }
        drop(stop);
        self.stops.replace(stops);
        self.render(sheet);
    }

    pub(super) fn reset(&self, sheet: &Sheet) {
        drop(self.settling.take());
        self.dismissal.take();
        if let Some(drag) = self.drag.take() {
            release_pointer(sheet, drag.source);
        }
        self.touch.take();
        self.stop.replace(Stop::Expanded);
        let style = sheet.panel.element.style();
        let _ = style.remove_property("--_sheet-detent");
        let _ = style.remove_property("translate");
    }

    fn begin(&self, sheet: &Sheet, source: Source, y: f64, time: f64, is_touch: bool) -> bool {
        if self.drag.get().is_some() || !sheet.can_interact() || !sheet.has_drag() {
            return false;
        }
        self.reconcile_dismissal(sheet);
        self.measure(sheet);
        if self.full_height.get() == 0.0 {
            return false;
        }
        drop(self.settling.take());
        let height = self.shown_height();
        self.drag.set(Some(Drag {
            source,
            start: y,
            last: y,
            time,
            velocity: 0.0,
            height,
            visible: height,
            is_touch,
        }));
        true
    }

    fn move_drag(&self, sheet: &Sheet, y: f64, time: f64) {
        let Some(mut drag) = self.drag.get() else {
            return;
        };
        if time > drag.time {
            drag.velocity = (y - drag.last) / (time - drag.time);
        }
        drag.time = time;
        drag.last = y;
        let full = self.full_height.get();
        let minimum = if sheet.allows_swipe_close() {
            0.0
        } else {
            self.lowest_height()
        };
        drag.visible = (drag.height + drag.start - y).min(full).max(minimum);
        self.drag.set(Some(drag));
        // Growing below the viewport keeps the panel attached to the bottom.
        let layout_height = if *self.stop.borrow() != Stop::Expanded
            && !self.is_peek(drag.height)
            && drag.visible <= drag.height
        {
            drag.height
        } else {
            full
        };
        let style = sheet.panel.element.style();
        let _ = style.set_property("--_sheet-detent", &format!("{layout_height}px"));
        let _ = style.set_property(
            "translate",
            &format!("0 {}px", layout_height - drag.visible),
        );
        self.update_scrim(sheet, drag.visible);
        sheet.panel.update_keyboard(sheet);
    }

    fn end(&self, sheet: &Sheet, commit: bool, time: f64) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        release_pointer(sheet, drag.source);
        let from = bounds(&sheet.panel.element).top();
        let should_close = if commit && sheet.can_interact() {
            let current = self.stop.borrow().clone();
            let next = release_stop(
                &self.stops.borrow(),
                current,
                drag,
                sheet.allows_swipe_close(),
                time,
            );
            if next == Stop::Close {
                true
            } else {
                self.stop.replace(next);
                false
            }
        } else {
            false
        };
        if should_close && drag.is_touch && sheet.can_play_drag_exit() {
            self.dismissal.set(Some(DragExit {
                distance: drag.visible,
                velocity: release_velocity(drag, time) * 1000.0,
                translation: f64::from(sheet.panel.element.offset_height()) - drag.visible,
            }));
            // The controlled answer starts the exit, never the release itself. Keep
            // the live panel and scrim in place until the host accepts or refuses it.
            sheet.request_close();
            sheet.schedule();
            return;
        }
        self.settle(sheet, from);
        if should_close {
            sheet.request_close();
        }
    }

    fn settle(&self, sheet: &Sheet, from: f64) {
        self.render(sheet);
        let delta = from - bounds(&sheet.panel.element).top();
        if delta != 0.0 && !sheet.reduced_motion() {
            *self.settling.borrow_mut() = sheet.slide(format!("translateY({delta}px)"));
        }
    }

    pub(super) fn take_exit(&self) -> Option<DragExit> {
        self.dismissal.take()
    }

    pub(super) fn reconcile_dismissal(&self, sheet: &Sheet) {
        if sheet.requested() && self.dismissal.take().is_some() {
            self.settle(sheet, bounds(&sheet.panel.element).top());
        }
    }

    pub(super) fn listeners(&self, sheet: &Sheet) -> Result<Vec<InputSubscription>, JsValue> {
        let defaults = InputListenerOptions::default();
        let passive = InputListenerOptions {
            is_passive: true,
            ..defaults
        };
        let mut listeners = Vec::new();
        for kind in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
        ] {
            listeners.push(sheet.listen(
                &sheet.panel.handle,
                kind,
                defaults,
                move |sheet, event| {
                    if property(event.as_ref(), "pointerId").as_f64().is_some() {
                        sheet
                            .gestures
                            .pointer(sheet, kind, event.unchecked_ref::<PointerEvent>());
                    }
                },
            )?);
        }
        listeners.push(sheet.listen(
            &sheet.doc,
            "touchstart",
            InputListenerOptions {
                is_capture: true,
                ..passive
            },
            |sheet, event| {
                if touch_count(&event) > 1 {
                    sheet.gestures.touch.take();
                    sheet.gestures.end(sheet, false, event.time_stamp());
                }
            },
        )?);
        listeners.push(sheet.listen(
            &sheet.panel.body,
            "touchstart",
            passive,
            |sheet, event| sheet.gestures.touch_start(sheet, &event),
        )?);
        listeners.push(sheet.listen(
            &sheet.panel.body,
            "touchmove",
            defaults,
            |sheet, event| sheet.gestures.touch_move(sheet, &event),
        )?);
        for kind in ["touchend", "touchcancel"] {
            listeners.push(sheet.listen(
                &sheet.panel.body,
                kind,
                passive,
                move |sheet, event| {
                    if sheet.gestures.changed_touch(&event).is_some() {
                        sheet.gestures.touch.take();
                        if sheet
                            .gestures
                            .drag
                            .get()
                            .is_some_and(|drag| drag.source == Source::Body)
                        {
                            sheet
                                .gestures
                                .end(sheet, kind == "touchend", event.time_stamp());
                        }
                    }
                },
            )?);
        }
        Ok(listeners)
    }

    fn pointer(&self, sheet: &Sheet, kind: &str, event: &PointerEvent) {
        let id = event.pointer_id();
        let source = Source::Handle(id);
        let y = number(event.as_ref(), "clientY");
        let time = event.time_stamp();
        if kind == "pointerdown" {
            if event.is_primary()
                && event.button() == 0
                && self.begin(sheet, source, y, time, event.pointer_type() == "touch")
                && sheet.panel.handle.set_pointer_capture(id).is_err()
            {
                self.end(sheet, false, time);
            }
        } else if self.drag.get().is_some_and(|drag| drag.source == source) {
            if kind == "pointermove" {
                self.move_drag(sheet, y, time);
            } else {
                self.end(sheet, kind == "pointerup", time);
            }
        }
    }

    fn touch_start(&self, sheet: &Sheet, event: &Event) {
        if touch_count(event) != 1 || !sheet.can_interact() || !sheet.has_drag() {
            return;
        }
        let Some(target) = event_element(event) else {
            return;
        };
        let body: &Element = &sheet.panel.body;
        if !sheet.panel.owns_focus(sheet, Some(&target))
            || closest(&target, "input,select,textarea,[contenteditable]").is_some()
        {
            return;
        }
        let Some(point) = changed_touches(event).next() else {
            return;
        };
        let mut scrollers = vec![body.clone()];
        let mut current = Some(target);
        while let Some(node) = current.filter(|node| node != body) {
            current = node.parent_element();
            if node.scroll_height() > node.client_height()
                && allows_scroll(&sheet.view, &node, "overflow-y")
            {
                scrollers.push(node);
            }
        }
        self.touch.replace(Some(Touch {
            id: point.id,
            x: point.x,
            y: point.y,
            scrollers,
            edge: None,
        }));
    }

    fn changed_touch(&self, event: &Event) -> Option<TouchPoint> {
        let id = self.touch.borrow().as_ref()?.id;
        changed_touches(event).find(|point| point.id == id)
    }

    fn touch_move(&self, sheet: &Sheet, event: &Event) {
        let Some(point) = self.changed_touch(event).filter(|_| sheet.can_interact()) else {
            return;
        };
        let time = event.time_stamp();
        let mut tracking = self.touch.borrow_mut();
        let Some(touch) = tracking.as_mut() else {
            return;
        };
        if self
            .drag
            .get()
            .is_some_and(|drag| drag.source == Source::Body)
        {
            // A native pan can reverse back into scrolling after reaching an edge.
            let has_reversed = touch
                .edge
                .is_some_and(|edge| (point.y - edge.y) * edge.direction <= 0.0);
            if has_reversed {
                touch.edge = None;
            }
            drop(tracking);
            if has_reversed {
                self.end(sheet, false, time);
            } else {
                if event.cancelable() {
                    event.prevent_default();
                }
                self.move_drag(sheet, point.y, time);
            }
            return;
        }
        let delta = point.y - touch.y;
        let sideways = (point.x - touch.x).abs();
        if sideways >= 8.0 && sideways >= delta.abs() {
            *tracking = None;
            return;
        }
        let is_down = delta > 0.0;
        let direction = if is_down { 1.0 } else { -1.0 };
        let can_travel = if is_down {
            sheet.allows_swipe_close() || self.shown_height() > self.lowest_height()
        } else {
            *self.stop.borrow() != Stop::Expanded
        };
        let origin = if delta == 0.0
            || !can_travel
            || touch.scrollers.iter().any(|node| can_scroll(node, is_down))
        {
            touch.edge = None;
            None
        } else if event.cancelable() {
            // Claim an edge pull before the browser commits it to native scrolling.
            if delta.abs() >= 4.0 {
                event.prevent_default();
            }
            (delta.abs() >= 8.0).then_some(touch.y)
        } else {
            // Once native scrolling owns the pan, count only travel past its edge.
            if touch.edge.is_none_or(|edge| edge.direction != direction) {
                touch.edge = Some(Edge {
                    direction,
                    y: point.y,
                });
            }
            touch
                .edge
                .filter(|edge| (point.y - edge.y) * direction >= 8.0)
                .map(|edge| edge.y)
        };
        drop(tracking);
        if let Some(origin) = origin
            && self.begin(sheet, Source::Body, origin, time, true)
        {
            self.move_drag(sheet, point.y, time);
        }
    }
}

fn detents(points: &str, full: f64, viewport: f64) -> Vec<Detent> {
    let mut candidates = points
        .split_whitespace()
        .filter_map(|point| {
            let (value, multiplier) = point
                .strip_suffix('%')
                .map(|value| (value, viewport / 100.0))
                .or_else(|| point.strip_suffix("px").map(|value| (value, 1.0)))?;
            let height = value.parse::<f64>().ok()? * multiplier;
            (height.is_finite() && height > 0.0).then(|| Detent {
                stop: Stop::Detent(point.to_owned()),
                height,
            })
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|a, b| b.height.total_cmp(&a.height));
    let mut stops = vec![Detent {
        stop: Stop::Expanded,
        height: full,
    }];
    let mut previous = full;
    for candidate in candidates {
        if previous - candidate.height >= 48.0 {
            previous = candidate.height;
            stops.push(candidate);
        }
    }
    stops
}

fn release_stop(stops: &[Detent], current: Stop, drag: Drag, can_close: bool, time: f64) -> Stop {
    let close = Detent {
        stop: Stop::Close,
        height: 0.0,
    };
    let points = stops.iter().chain(can_close.then_some(&close));
    let velocity = release_velocity(drag, time);
    if velocity.abs() > 1.0 && (drag.visible - drag.height).abs() > 6.0 {
        let mut points = points;
        let next = if velocity > 0.0 {
            points.find(|point| point.height < drag.height)
        } else {
            points.rfind(|point| point.height > drag.height)
        };
        next.map_or(current, |point| point.stop.clone())
    } else {
        points
            .fold(
                (current, (drag.height - drag.visible).abs()),
                |best, point| {
                    let distance = (point.height - drag.visible).abs();
                    if distance < best.1 {
                        (point.stop.clone(), distance)
                    } else {
                        best
                    }
                },
            )
            .0
    }
}

fn release_velocity(drag: Drag, time: f64) -> f64 {
    if time - drag.time < 100.0 {
        drag.velocity
    } else {
        0.0
    }
}

fn release_pointer(sheet: &Sheet, source: Source) {
    if let Source::Handle(id) = source
        && sheet.panel.handle.has_pointer_capture(id)
    {
        let _ = sheet.panel.handle.release_pointer_capture(id);
    }
}

fn can_scroll(node: &Element, is_down: bool) -> bool {
    let scroll = number(node.as_ref(), "scrollTop");
    if is_down {
        scroll > 1.0
    } else {
        scroll + f64::from(node.client_height()) < f64::from(node.scroll_height()) - 1.0
    }
}

fn touch_count(event: &Event) -> u32 {
    number(&property(event.as_ref(), "touches"), "length") as u32
}

fn changed_touches(event: &Event) -> impl Iterator<Item = TouchPoint> + use<> {
    let touches = property(event.as_ref(), "changedTouches");
    (0..number(&touches, "length") as u32).filter_map(move |index| {
        let point = property(&touches, &index.to_string());
        (!point.is_null() && !point.is_undefined()).then(|| TouchPoint {
            id: number(&point, "identifier"),
            x: number(&point, "clientX"),
            y: number(&point, "clientY"),
        })
    })
}
