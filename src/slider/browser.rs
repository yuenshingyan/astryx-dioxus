use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Math, Number, Object, Reflect};
use web_sys::{
    Element as DomElement, Event, FocusOptions, HtmlElement, HtmlInputElement,
    KeyboardEvent as DomKeyEvent, PointerEvent as DomPointerEvent, Window,
};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

const INPUT: &str = ".astryx-slider__input";
const HYSTERESIS: f64 = 10.0;
const SAMPLE_WINDOW_MS: f64 = 80.0;

#[wasm_bindgen]
extern "C" {
    type LayoutElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &LayoutElement) -> JsValue;

    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &MutationObserver,
        target: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn use_slider_mount() -> EventHandler<MountedEvent> {
    let slot = use_hook(|| Rc::new(RefCell::new(None::<Registration>)));
    let cleanup = slot.clone();
    use_drop(move || drop(cleanup.take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(slot.take());
        if let Some(track) = event.data().downcast::<DomElement>() {
            slot.replace(Registration::attach(track));
        }
    })
}

struct Registration {
    listeners: Vec<InputSubscription>,
    observer: MutationObserver,
    _mutations: Closure<dyn Fn(Array)>,
    slider: Rc<SliderBrowser>,
}

impl Registration {
    fn attach(track: &DomElement) -> Option<Self> {
        let slider = SliderBrowser::new(track.clone())?;
        let weak = Rc::downgrade(&slider);
        let mutations = Closure::<dyn Fn(Array)>::own_aborting(move |records: Array| {
            let Some(slider) = weak.upgrade() else { return };
            if slider.is_disabled() {
                slider.finish(false);
            }
            for record in records.iter() {
                let target = field(&record, "target");
                if let Some(thumb) = slider
                    .thumbs
                    .iter()
                    .find(|thumb| Object::is(&target, thumb.as_ref()))
                {
                    sync_thumb(thumb);
                }
            }
        });
        let constructor = field(slider.view.as_ref(), "MutationObserver")
            .dyn_into::<Function>()
            .ok()?;
        let observer = Reflect::construct(&constructor, &Array::of1(mutations.as_js_value()))
            .ok()?
            .unchecked_into();
        let mut registration = Self {
            listeners: Vec::new(),
            observer,
            _mutations: mutations,
            slider,
        };
        let options = Object::new();
        for name in ["subtree", "attributes"] {
            set(&options, name, &JsValue::TRUE);
        }
        let filter: Array = ["data-value", "data-disabled", "min", "max"]
            .into_iter()
            .map(JsValue::from_str)
            .collect();
        set(&options, "attributeFilter", filter.as_ref());
        registration.observer.observe(track, &options).ok()?;
        for kind in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
            "keydown",
            "input",
            "change",
            "click",
            "transitionend",
        ] {
            registration.listen(track.as_ref(), kind, false, SliderBrowser::handle_event)?;
        }
        for kind in ["input", "change"] {
            registration.listen(track.as_ref(), kind, true, SliderBrowser::guard_native)?;
        }
        if let Some(form) = track.closest("form").ok()? {
            registration.listen(form.as_ref(), "reset", true, |slider, event| {
                if event.target() == event.current_target() {
                    slider.restore();
                }
            })?;
        }
        registration.slider.sync();
        Some(registration)
    }

    fn listen(
        &mut self,
        target: &web_sys::EventTarget,
        kind: &str,
        is_capture: bool,
        run: fn(&SliderBrowser, Event),
    ) -> Option<()> {
        let weak = Rc::downgrade(&self.slider);
        self.listeners.push(
            listen_input(
                target,
                kind,
                move |event| {
                    if let Some(slider) = weak.upgrade() {
                        run(&slider, event);
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture,
                    ..Default::default()
                },
            )
            .ok()?,
        );
        Some(())
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.slider.is_active.set(false);
        self.listeners.clear();
        self.observer.disconnect();
        self.slider.finish(false);
        self.slider.end_tap();
        self.slider.clear_restore();
    }
}

#[derive(Clone, Copy)]
struct Rect {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

impl Rect {
    fn of(element: &DomElement) -> Self {
        let rect = element.unchecked_ref::<LayoutElement>().bounds();
        Self {
            left: number(&rect, "left"),
            right: number(&rect, "right"),
            top: number(&rect, "top"),
            bottom: number(&rect, "bottom"),
            width: number(&rect, "width"),
            height: number(&rect, "height"),
        }
    }

    fn contains(self, x: f64, y: f64, padding: f64) -> bool {
        x >= self.left - padding
            && x <= self.right + padding
            && y >= self.top - padding
            && y <= self.bottom + padding
    }
}

#[derive(Clone, Copy)]
enum Axis {
    Inline,
    InlineRtl,
    Vertical,
}

#[derive(Clone, Copy)]
struct Geometry {
    rect: Rect,
    axis: Axis,
    length: f64,
    travel: f64,
    start: f64,
}

impl Geometry {
    fn position(self, x: f64, y: f64) -> (f64, f64) {
        match self.axis {
            Axis::Inline => (x, y),
            Axis::InlineRtl => (-x, y),
            Axis::Vertical => (-y, x),
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Pending,
    Cancelled,
    Dragging {
        offset: f64,
    },
    Settling {
        start: f64,
        target: f64,
        velocity: f64,
        started: f64,
    },
}

struct Gesture {
    id: i32,
    kind: String,
    geometry: Geometry,
    along: f64,
    cross: f64,
    mark: Option<f64>,
    origin: f64,
    last: f64,
    thumb: Option<usize>,
    is_relative: bool,
    is_coincident: bool,
    phase: Phase,
    samples: VecDeque<(f64, f64)>,
}

impl Gesture {
    fn report(&self) -> Option<Report> {
        Some(Report {
            thumb: self.thumb?,
            last: self.last,
            origin: self.origin,
            is_coincident: self.is_coincident,
        })
    }
}

#[derive(Clone, Copy)]
struct Report {
    thumb: usize,
    last: f64,
    origin: f64,
    is_coincident: bool,
}

struct SliderBrowser {
    track: DomElement,
    view: Window,
    thumbs: Vec<HtmlInputElement>,
    range_event: Option<DomElement>,
    is_active: Cell<bool>,
    gesture: RefCell<Option<Gesture>>,
    frame: Cell<Option<i32>>,
    restore_timer: Cell<Option<i32>>,
    tap_timer: Cell<Option<i32>>,
    tick: Closure<dyn Fn(f64)>,
    resync: Closure<dyn Fn()>,
    clear_tap: Closure<dyn Fn()>,
}

impl SliderBrowser {
    fn new(track: DomElement) -> Option<Rc<Self>> {
        let view = track.owner_document()?.default_view()?;
        let nodes = track.query_selector_all(INPUT).ok()?;
        let thumbs: Vec<HtmlInputElement> = (0..nodes.length())
            .filter_map(|index| nodes.item(index)?.dyn_into().ok())
            .collect();
        if !matches!(thumbs.len(), 1 | 2) {
            return None;
        }
        let range_event = track.query_selector(".astryx-slider__range-event").ok()?;
        Some(Rc::new_cyclic(|weak: &Weak<Self>| {
            let tick = weak.clone();
            let resync = weak.clone();
            let clear_tap = weak.clone();
            Self {
                track,
                view,
                thumbs,
                range_event,
                is_active: Cell::new(true),
                gesture: RefCell::new(None),
                frame: Cell::new(None),
                restore_timer: Cell::new(None),
                tap_timer: Cell::new(None),
                tick: Closure::own_aborting(move |now| {
                    if let Some(slider) = tick.upgrade() {
                        slider.frame.set(None);
                        slider.settle_tick(now);
                    }
                }),
                resync: Closure::own_aborting(move || {
                    if let Some(slider) = resync.upgrade() {
                        slider.restore_timer.set(None);
                        slider.sync();
                    }
                }),
                clear_tap: Closure::own_aborting(move || {
                    if let Some(slider) = clear_tap.upgrade() {
                        slider.end_tap();
                    }
                }),
            }
        }))
    }

    fn handle_event(&self, event: Event) {
        match event.type_().as_str() {
            "pointerdown" => {
                self.end_tap();
                if let Some(pointer) = event.dyn_ref() {
                    self.pointer_down(pointer);
                }
            }
            "pointermove" => {
                if let Some(pointer) = event.dyn_ref() {
                    self.pointer_move(pointer);
                }
            }
            "pointerup" => {
                if let Some(pointer) = event.dyn_ref() {
                    self.pointer_up(pointer);
                }
            }
            "pointercancel" | "lostpointercapture" => {
                if let Some(pointer) = event.dyn_ref::<DomPointerEvent>()
                    && self.gesture.borrow().as_ref().is_some_and(|state| {
                        state.id == pointer.pointer_id()
                            && !matches!(state.phase, Phase::Settling { .. })
                    })
                {
                    self.finish(true);
                }
            }
            "keydown" => {
                if let Some(key) = event.dyn_ref() {
                    self.key_down(key);
                }
            }
            "input" if self.is_disabled() => self.restore(),
            "change" => self.restore(),
            "click" if self.event_thumb(&event).is_some() => event.prevent_default(),
            "transitionend"
                if target(&event).is_some_and(|target| {
                    target.matches(".astryx-slider__thumb").unwrap_or(false)
                }) && field(event.as_ref(), "propertyName")
                    .as_string()
                    .is_some_and(|name| name.starts_with("inset-")) =>
            {
                self.end_tap();
            }
            _ => (),
        }
    }

    fn event_thumb(&self, event: &Event) -> Option<usize> {
        let target = event.target()?;
        self.thumbs
            .iter()
            .position(|thumb| Object::is(target.as_ref(), thumb.as_ref()))
    }

    fn guard_native(&self, event: Event) {
        // Native touch input may still fire despite cancelled pointerdown.
        if event.is_trusted()
            && self.event_thumb(&event).is_some()
            && (self.gesture.borrow().is_some() || self.is_disabled())
        {
            self.sync();
            event.stop_immediate_propagation();
        }
    }

    fn is_disabled(&self) -> bool {
        self.track.has_attribute("data-disabled")
    }

    fn sync(&self) {
        self.thumbs.iter().for_each(sync_thumb);
    }

    fn restore(&self) {
        if !self.is_active.get() {
            return;
        }
        self.clear_restore();
        self.restore_timer.set(
            self.view
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    self.resync.as_js_value().unchecked_ref(),
                    0,
                )
                .ok(),
        );
    }

    fn clear_restore(&self) {
        if let Some(timer) = self.restore_timer.take() {
            self.view.clear_timeout_with_handle(timer);
        }
    }

    fn end_tap(&self) {
        if let Some(timer) = self.tap_timer.take() {
            self.view.clear_timeout_with_handle(timer);
        }
        let _ = self.track.remove_attribute("data-tap");
    }

    fn animate_tap(&self) {
        let _ = self.track.set_attribute("data-tap", "");
        self.tap_timer.set(
            self.view
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    self.clear_tap.as_js_value().unchecked_ref(),
                    400,
                )
                .ok(),
        );
    }

    fn emit(&self, target: &DomElement, kind: &str) {
        let Ok(constructor) = field(self.view.as_ref(), "Event").dyn_into::<Function>() else {
            return;
        };
        let options = Object::new();
        set(&options, "bubbles", &JsValue::TRUE);
        set(&options, "composed", &JsValue::TRUE);
        if let Ok(event) =
            Reflect::construct(&constructor, &Array::of2(&kind.into(), options.as_ref()))
        {
            let _ = target.dispatch_event(event.unchecked_ref());
        }
    }

    fn emit_thumb(&self, index: usize, value: f64, kind: &str) {
        if !self.is_active.get() {
            return;
        }
        let thumb = &self.thumbs[index];
        thumb.set_value(&value.to_string());
        self.emit(thumb, kind);
    }

    fn report(&self, report: Option<Report>, kind: &str) {
        if !self.is_active.get() {
            return;
        }
        let Some(report) = report else { return };
        if !report.is_coincident {
            self.emit_thumb(report.thumb, report.last, kind);
        } else if let Some(target) = &self.range_event {
            // A coincident reversal resets the other thumb in the same report.
            let (lower, upper) = if report.thumb == 0 {
                (report.last, report.origin)
            } else {
                (report.origin, report.last)
            };
            target.set_text_content(Some(&format!("{lower},{upper}")));
            self.emit(target, kind);
        }
    }

    fn constrain(&self, index: usize, raw: f64, should_snap: bool) -> f64 {
        let min = attribute(&self.track, "data-min");
        let step = attribute(&self.track, "data-step");
        let thumb = &self.thumbs[index];
        let snapped = min + Math::round((raw - min) / step) * step;
        let value = if should_snap && snapped.is_finite() {
            // The scale bounds and marks retain precision; only arithmetic noise is rounded.
            Number::from(snapped)
                .to_precision(15)
                .ok()
                .and_then(|value| value.as_string()?.parse().ok())
                .unwrap_or(snapped)
        } else {
            raw
        };
        clamp(value, attribute(thumb, "min"), attribute(thumb, "max"))
    }

    fn axis(&self) -> Axis {
        if self.track.has_attribute("data-vertical") {
            Axis::Vertical
        } else if self
            .view
            .get_computed_style(&self.track)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("direction").ok())
            .as_deref()
            == Some("rtl")
        {
            Axis::InlineRtl
        } else {
            Axis::Inline
        }
    }

    fn geometry(&self) -> Geometry {
        let rect = Rect::of(&self.track);
        let axis = self.axis();
        let (length, start) = match axis {
            Axis::Vertical => (rect.height, -rect.bottom),
            Axis::InlineRtl => (rect.width, -rect.right),
            Axis::Inline => (rect.width, rect.left),
        };
        let radius = self.thumbs[0]
            .next_element_sibling()
            .and_then(|face| face.dyn_into::<HtmlElement>().ok())
            .map_or(0.0, |face| f64::from(face.offset_width()) / 2.0);
        Geometry {
            rect,
            axis,
            length,
            travel: (length - 2.0 * radius).max(1.0),
            start: start + radius,
        }
    }

    fn value_delta(&self, progress: f64) -> f64 {
        attribute(&self.track, "data-max") * progress
            - attribute(&self.track, "data-min") * progress
    }

    fn track_value(&self, geometry: Geometry, along: f64) -> f64 {
        let progress = clamp((along - geometry.start) / geometry.travel, 0.0, 1.0);
        attribute(&self.track, "data-min") * (1.0 - progress)
            + attribute(&self.track, "data-max") * progress
    }

    fn nearest(&self, value: f64) -> usize {
        let [lower, upper] = self.thumbs.as_slice() else {
            return 0;
        };
        let lower = rendered(lower);
        let upper = rendered(upper);
        let is_lower = if lower == upper {
            value < lower
        } else {
            value <= lower / 2.0 + upper / 2.0
        };
        usize::from(!is_lower)
    }

    fn set_thumb(&self, state: &mut Gesture, index: usize) {
        if let Some(previous) = state.thumb.replace(index)
            && previous != index
        {
            let _ = self.thumbs[previous].remove_attribute("data-pressed");
        }
        let _ = self.thumbs[index].set_attribute("data-pressed", &state.kind);
    }

    fn constrain_gesture(&self, state: &Gesture, raw: f64, should_snap: bool) -> f64 {
        let Some(index) = state.thumb else { return raw };
        let next = self.constrain(index, raw, should_snap);
        match (state.is_coincident, index) {
            (true, 0) => js_min(next, state.origin),
            (true, _) => js_max(next, state.origin),
            _ => next,
        }
    }

    fn update(&self, state: &mut Gesture, raw: f64, should_snap: bool) -> Option<Report> {
        let next = self.constrain_gesture(state, raw, should_snap);
        if next == state.last {
            return None;
        }
        state.last = next;
        state.report()
    }

    fn finish(&self, should_report: bool) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        let Some(state) = self.gesture.take() else {
            return;
        };
        if let Some(index) = state.thumb {
            let _ = self.thumbs[index].remove_attribute("data-pressed");
        }
        if self.track.has_pointer_capture(state.id) {
            let _ = self.track.release_pointer_capture(state.id);
        }
        if should_report
            && matches!(state.phase, Phase::Dragging { .. } | Phase::Settling { .. })
            && !self.is_disabled()
        {
            self.report(state.report(), "change");
        }
        self.restore();
    }

    fn pointer_down(&self, event: &DomPointerEvent) {
        let Some(target) = target(event) else { return };
        let hit = target.closest(INPUT).ok().flatten().and_then(|hit| {
            self.thumbs
                .iter()
                .position(|thumb| Object::is(hit.as_ref(), thumb.as_ref()))
        });
        let platform = field(&field(self.view.as_ref(), "navigator"), "platform");
        if event.button() != 0
            || !event.is_primary()
            || (event.ctrl_key()
                && platform
                    .as_string()
                    .is_some_and(|platform| platform.contains("Mac")))
        {
            if hit.is_some() {
                event.prevent_default();
            }
            return;
        }
        if self.is_disabled() {
            event.prevent_default();
            focus(&self.thumbs[hit.unwrap_or(0)]);
            return;
        }
        if self
            .gesture
            .borrow()
            .as_ref()
            .is_some_and(|state| matches!(state.phase, Phase::Settling { .. }))
        {
            self.finish(true);
        }
        if !self.is_active.get() || self.gesture.borrow().is_some() {
            if hit.is_some() {
                event.prevent_default();
            }
            return;
        }
        let geometry = self.geometry();
        let kind = event.pointer_type();
        let (x, y) = coordinates(event);
        let (along, cross) = geometry.position(x, y);
        let mark = target
            .closest("[data-mark-value]")
            .ok()
            .flatten()
            .map(|mark| attribute(&mark, "data-mark-value"));
        let is_thumb = hit.is_some_and(|index| {
            kind == "touch"
                || self.thumbs[index]
                    .next_element_sibling()
                    .is_some_and(|face| Rect::of(&face).contains(x, y, 0.0))
        });
        let is_coincident =
            matches!(self.thumbs.as_slice(), [lower, upper] if rendered(lower) == rendered(upper));
        let raw = mark.unwrap_or_else(|| self.track_value(geometry, along));
        let index = if is_thumb && (kind != "touch" || is_coincident) {
            hit.unwrap_or(0)
        } else {
            self.nearest(raw)
        };
        let origin = rendered(&self.thumbs[index]);
        let mut state = Gesture {
            id: event.pointer_id(),
            kind,
            geometry,
            along,
            cross,
            mark,
            origin,
            last: origin,
            thumb: None,
            is_relative: is_thumb,
            is_coincident: is_coincident && is_thumb,
            phase: Phase::Pending,
            samples: VecDeque::from([(event.time_stamp(), along)]),
        };
        if hit.is_some() || state.kind == "mouse" {
            event.prevent_default();
        }
        let should_focus = is_thumb || state.kind == "mouse";
        if should_focus {
            self.set_thumb(&mut state, index);
        }
        self.gesture.replace(Some(state));
        if should_focus {
            focus(&self.thumbs[index]);
        }
        // Focusing can synchronously dispatch events. Recheck the gesture
        // and read its live bounds before dispatching the first input.
        let report = {
            let mut slot = self.gesture.borrow_mut();
            let Some(state) = slot.as_mut().filter(|state| state.id == event.pointer_id()) else {
                return;
            };
            if state.kind == "mouse" && !is_thumb {
                state.phase = Phase::Dragging { offset: 0.0 };
                self.update(state, raw, mark.is_none())
            } else {
                None
            }
        };
        self.report(report, "input");
        if self
            .gesture
            .borrow()
            .as_ref()
            .is_some_and(|state| state.id == event.pointer_id())
        {
            let _ = self.track.set_pointer_capture(event.pointer_id());
        }
    }

    fn pointer_move(&self, event: &DomPointerEvent) {
        let mut slot = self.gesture.borrow_mut();
        let Some(state) = slot.as_mut() else { return };
        if state.id != event.pointer_id()
            || self.is_disabled()
            || matches!(state.phase, Phase::Cancelled | Phase::Settling { .. })
        {
            return;
        }
        let (x, y) = coordinates(event);
        let (along, cross) = state.geometry.position(x, y);
        let delta = along - state.along;
        let cross = cross - state.cross;
        let distance = delta.hypot(cross);
        let mut focus_index = None;
        let mut should_read_origin = false;
        let offset = match state.phase {
            Phase::Dragging { offset } => offset,
            Phase::Pending => {
                if !state.is_relative && state.kind == "touch" {
                    if distance > HYSTERESIS {
                        state.phase = Phase::Cancelled;
                    }
                    return;
                }
                let is_mouse = state.kind == "mouse";
                if (if is_mouse { distance } else { delta.abs() }) <= HYSTERESIS {
                    return;
                }
                if !is_mouse && cross.abs() > delta.abs() {
                    state.phase = Phase::Cancelled;
                    return;
                }
                let offset = if is_mouse {
                    HYSTERESIS * delta / distance
                } else {
                    delta.signum() * HYSTERESIS
                };
                state.phase = Phase::Dragging { offset };
                if state.thumb.is_none() {
                    let index = self.nearest(self.track_value(state.geometry, along));
                    self.set_thumb(state, index);
                    should_read_origin = true;
                    focus_index = Some(index);
                }
                offset
            }
            _ => return,
        };
        let travel = delta - offset;
        if state.is_coincident && travel != 0.0 {
            let index = usize::from(travel >= 0.0);
            if state.thumb != Some(index) {
                self.set_thumb(state, index);
                focus_index = Some(index);
            }
        }
        drop(slot);
        if let Some(index) = focus_index {
            focus(&self.thumbs[index]);
        }
        let mut slot = self.gesture.borrow_mut();
        let Some(state) = slot.as_mut().filter(|state| state.id == event.pointer_id()) else {
            return;
        };
        if should_read_origin && let Some(index) = state.thumb {
            state.last = rendered(&self.thumbs[index]);
        }
        let raw = if state.is_relative {
            state.origin + self.value_delta(travel / state.geometry.length)
        } else {
            self.track_value(state.geometry, along)
        };
        let should_snap = !state.is_coincident || travel != 0.0;
        let report = self.update(state, raw, should_snap);
        let time = event.time_stamp();
        state.samples.push_back((time, along));
        while state.samples.len() > 1
            && state
                .samples
                .front()
                .is_some_and(|sample| time - sample.0 > SAMPLE_WINDOW_MS)
        {
            state.samples.pop_front();
        }
        drop(slot);
        self.report(report, "input");
    }

    fn pointer_up(&self, event: &DomPointerEvent) {
        let mut slot = self.gesture.borrow_mut();
        let Some(state) = slot.as_mut() else { return };
        if state.id != event.pointer_id() || matches!(state.phase, Phase::Settling { .. }) {
            return;
        }
        if self.is_disabled() {
            drop(slot);
            self.finish(false);
            return;
        }
        let (x, y) = coordinates(event);
        let (along, cross) = state.geometry.position(x, y);
        if !matches!(state.phase, Phase::Dragging { .. }) {
            let distance = (along - state.along).hypot(cross - state.cross);
            if matches!(state.phase, Phase::Cancelled)
                || state.is_relative
                || state.kind == "mouse"
                || distance > HYSTERESIS
            {
                drop(slot);
                self.finish(false);
                return;
            }
            let raw = state
                .mark
                .unwrap_or_else(|| self.track_value(state.geometry, along));
            let index = self.nearest(raw);
            self.set_thumb(state, index);
            drop(slot);
            focus(&self.thumbs[index]);
            let mut slot = self.gesture.borrow_mut();
            let Some(state) = slot.as_mut().filter(|state| state.id == event.pointer_id()) else {
                return;
            };
            state.last = rendered(&self.thumbs[index]);
            state.phase = Phase::Dragging { offset: 0.0 };
            if state.kind == "touch" {
                self.animate_tap();
            }
            let should_snap = state.mark.is_none();
            let report = self.update(state, raw, should_snap);
            drop(slot);
            self.report(report, "input");
            self.finish(true);
            return;
        }
        if state.kind != "touch" {
            drop(slot);
            self.finish(true);
            return;
        }
        let velocity = state.samples.front().map_or(0.0, |&(time, position)| {
            let elapsed = event.time_stamp() - time;
            if elapsed > 0.0 && elapsed <= SAMPLE_WINDOW_MS {
                (along - position) / elapsed * 1000.0
            } else {
                0.0
            }
        });
        let rate = 0.996;
        let projection = if state.geometry.rect.contains(x, y, 24.0) {
            velocity / 1000.0 * rate / (1.0 - rate) * 0.4
        } else {
            0.0
        };
        let length = state.geometry.length;
        let target = self.constrain_gesture(
            state,
            state.last + self.value_delta(projection / length),
            true,
        );
        if target == state.last {
            let report = self.update(state, target, true);
            drop(slot);
            self.report(report, "input");
            self.finish(true);
            return;
        }
        let clock = field(self.view.as_ref(), "performance");
        let started = field(&clock, "now")
            .dyn_into::<Function>()
            .ok()
            .and_then(|now| now.call0(&clock).ok())
            .and_then(|value| value.as_f64())
            .unwrap_or_else(|| event.time_stamp());
        state.phase = Phase::Settling {
            start: state.last,
            target,
            velocity: self.value_delta(velocity / length),
            started,
        };
        drop(slot);
        self.request_frame();
    }

    fn request_frame(&self) {
        if let Ok(frame) = self
            .view
            .request_animation_frame(self.tick.as_js_value().unchecked_ref())
        {
            self.frame.set(Some(frame));
        } else {
            self.finish(true);
        }
    }

    fn settle_tick(&self, now: f64) {
        if self.is_disabled() {
            self.finish(false);
            return;
        }
        let mut slot = self.gesture.borrow_mut();
        let Some(state) = slot.as_mut() else { return };
        let Phase::Settling {
            start,
            target,
            velocity,
            started,
        } = state.phase
        else {
            return;
        };
        let elapsed = (now - started) / 1000.0;
        let has_finished = elapsed >= 0.45;
        // The original release is a critically damped 0.4-second response.
        let omega = std::f64::consts::TAU / 0.4;
        let offset = start - target;
        let value = if has_finished {
            target
        } else {
            target + (offset + (velocity + omega * offset) * elapsed) * (-omega * elapsed).exp()
        };
        let report = self.update(state, value, true);
        drop(slot);
        self.report(report, "input");
        if has_finished {
            self.finish(true);
        } else if self
            .gesture
            .borrow()
            .as_ref()
            .is_some_and(|state| matches!(state.phase, Phase::Settling { .. }))
        {
            self.request_frame();
        }
    }

    fn key_down(&self, event: &DomKeyEvent) {
        let Some(index) = self.event_thumb(event) else {
            return;
        };
        let is_disabled = self.is_disabled();
        if event.default_prevented()
            || (!is_disabled && (event.alt_key() || event.ctrl_key() || event.meta_key()))
        {
            return;
        }
        let thumb = &self.thumbs[index];
        let current = rendered(thumb);
        let step = attribute(&self.track, "data-step");
        let inline = if matches!(self.axis(), Axis::InlineRtl) {
            -1.0
        } else {
            1.0
        };
        let key = event.key();
        let raw = match key.as_str() {
            "ArrowLeft" => current - step * inline,
            "ArrowRight" => current + step * inline,
            "ArrowDown" => current - step,
            "ArrowUp" => current + step,
            "PageDown" => current - 10.0 * step,
            "PageUp" => current + 10.0 * step,
            "Home" => attribute(thumb, "min"),
            "End" => attribute(thumb, "max"),
            _ => return,
        };
        event.prevent_default();
        if is_disabled {
            return;
        }
        self.finish(true);
        self.end_tap();
        let next = self.constrain(index, raw, !matches!(key.as_str(), "Home" | "End"));
        if next != current {
            self.emit_thumb(index, next, "input");
        }
        self.emit_thumb(index, next, "change");
    }
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}
fn set(object: &Object, name: &str, value: &JsValue) {
    let _ = Reflect::set(object, &name.into(), value);
}
fn number(value: &JsValue, name: &str) -> f64 {
    field(value, name).as_f64().unwrap_or(f64::NAN)
}
fn attribute(element: &DomElement, name: &str) -> f64 {
    element
        .get_attribute(name)
        .map_or(0.0, |value| value.parse().unwrap_or(f64::NAN))
}
fn rendered(thumb: &HtmlInputElement) -> f64 {
    attribute(thumb, "data-value")
}
fn target(event: &Event) -> Option<DomElement> {
    event.target()?.dyn_into().ok()
}
fn coordinates(event: &DomPointerEvent) -> (f64, f64) {
    (
        number(event.as_ref(), "clientX"),
        number(event.as_ref(), "clientY"),
    )
}
fn sync_thumb(thumb: &HtmlInputElement) {
    if let Some(value) = thumb.get_attribute("data-value") {
        thumb.set_value(&value);
    }
}
fn focus(thumb: &HtmlInputElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = thumb.focus_with_options(&options);
}
fn js_min(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else {
        left.min(right)
    }
}
fn js_max(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else {
        left.max(right)
    }
}
fn clamp(value: f64, lower: f64, upper: f64) -> f64 {
    js_min(upper, js_max(lower, value))
}
