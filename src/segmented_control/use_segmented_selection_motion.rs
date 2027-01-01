use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Reflect};
use web_sys::{
    Document, Element, Event, EventTarget, FocusOptions, HtmlElement, KeyboardEvent,
    MediaQueryList, PointerEvent, Window,
};

use super::browser::{ITEM, Observation, is_enabled, is_selected, items, owns};
use crate::motion::theme_timing::read_first_transition;
use crate::private_attributes::reduced_motion::theme_reduces_motion;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

use self::fade::{FadeLayers, report};

mod fade;

const LENS: &str = "data-segmented-lens";
const FADE: &str = "data-segmented-fade";
const TRANSITION: &str = "data-segmented-transition";
const CARRY: &str = "data-segmented-carry";
const TRACKING: &str = "data-segmented-tracking";
const FACE: &str = "data-segmented-face";
const PRESSED: &str = "data-segmented-pressed";

#[wasm_bindgen]
extern "C" {
    type LayoutElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &LayoutElement) -> JsValue;

    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &LayoutElement) -> JsValue;
}

pub(super) struct SelectionMotion {
    listeners: Vec<InputSubscription>,
    mutation: Option<Observation>,
    state: Rc<Controller>,
}

impl SelectionMotion {
    pub(super) fn attach(root: &Element) -> Option<Self> {
        let state = Controller::new(root.dyn_ref::<HtmlElement>()?.clone())?;
        let weak = Rc::downgrade(&state);
        let mutation = Observation::new(
            root,
            &state.view,
            &[
                "aria-checked",
                "aria-disabled",
                "hidden",
                "inert",
                "data-size",
                "data-fill",
                "data-astryx-reduced-motion",
                "dir",
            ],
            move || {
                if let Some(state) = weak.upgrade() {
                    state.sync();
                }
            },
        )?;
        let mut registration = Self {
            listeners: Vec::new(),
            mutation: Some(mutation),
            state: state.clone(),
        };
        state.resize.as_ref()?.observe(root, ResizeBox::Content);
        for kind in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
        ] {
            registration.listen(root, kind, false, Controller::pointer)?;
        }
        registration.listen(root, "click", true, Controller::click)?;
        registration.listen(&state.document, "keydown", false, Controller::key_down)?;
        registration.listen(&state.view, "blur", false, |state, _| state.cancel())?;
        for media in [&state.coarse, &state.reduced, &state.forced] {
            registration.listen(media, "change", false, |state, _| state.reset())?;
        }
        state.sync();
        Some(registration)
    }

    fn listen(
        &mut self,
        target: &EventTarget,
        kind: &str,
        is_capture: bool,
        run: fn(&Controller, Event),
    ) -> Option<()> {
        let weak = Rc::downgrade(&self.state);
        self.listeners.push(
            listen_input(
                target,
                kind,
                move |event| {
                    if let Some(state) = weak.upgrade() {
                        run(&state, event);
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

impl Drop for SelectionMotion {
    fn drop(&mut self) {
        self.listeners.clear();
        drop(self.mutation.take());
        self.state.is_active.set(false);
        if let Some(resize) = &self.state.resize {
            resize.disconnect();
        }
        self.state.cancel_frame();
        self.state.clear_press();
        self.state.settle(None, Transition::None);
        let style = self.state.root.style();
        for property in [
            "lens-x",
            "lens-y",
            "lens-width",
            "lens-height",
            "fade-x",
            "fade-y",
            "fade-width",
            "fade-height",
            "transform",
            "opacity",
            "fade-opacity",
            "duration",
            "easing",
        ] {
            let _ = style.remove_property(&format!("--_segmented-{property}"));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct BoxGeometry {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl BoxGeometry {
    fn center(self) -> f64 {
        self.x + self.width / 2.0
    }

    fn distance(self, x: f64) -> f64 {
        (self.x - x).max(0.0).max(x - self.x - self.width)
    }

    fn transform_to(self, base: Self) -> String {
        format!(
            "translate({}px, {}px) scale({}, {})",
            self.x - base.x,
            self.y - base.y,
            self.width / base.width,
            self.height / base.height
        )
    }
}

struct Measure {
    left: f64,
    scale_x: f64,
    boxes: Vec<(HtmlElement, BoxGeometry)>,
}

impl Measure {
    fn point(&self, x: f64) -> f64 {
        (x - self.left) / self.scale_x
    }

    fn for_item(&self, item: &HtmlElement) -> Option<BoxGeometry> {
        self.boxes
            .iter()
            .find(|(element, _)| element == item)
            .map(|&(_, geometry)| geometry)
    }

    fn nearest(&self, x: f64) -> Option<&(HtmlElement, BoxGeometry)> {
        self.boxes.iter().reduce(|best, candidate| {
            if candidate.1.distance(x) < best.1.distance(x) {
                candidate
            } else {
                best
            }
        })
    }
}

#[derive(Clone, Copy)]
enum Transition {
    None,
    Move(BoxGeometry),
    Fade(BoxGeometry),
}

#[derive(Clone, Copy)]
enum Surface {
    Preview,
    Carry,
    Lift,
}

#[derive(Clone)]
struct Press {
    id: i32,
    item: HtmlElement,
    surface: Surface,
    offset: f64,
}

impl Press {
    fn carries(&self) -> bool {
        !matches!(self.surface, Surface::Preview)
    }
}

#[derive(Clone, Copy)]
enum MotionCause {
    ValueChange,
    TouchRelease,
}

struct Controller {
    root: HtmlElement,
    document: Document,
    view: Window,
    coarse: MediaQueryList,
    reduced: MediaQueryList,
    forced: MediaQueryList,
    resize: Option<ResizeObservation>,
    is_active: Cell<bool>,
    options: RefCell<Vec<HtmlElement>>,
    selected: RefCell<Option<HtmlElement>>,
    settled: Cell<Option<BoxGeometry>>,
    base: Cell<Option<BoxGeometry>>,
    fades: RefCell<Option<FadeLayers>>,
    cause: Cell<MotionCause>,
    press: RefCell<Option<Press>>,
    suppressed_click: Cell<Option<i32>>,
    colored: RefCell<Option<HtmlElement>>,
    pressed: RefCell<Option<HtmlElement>>,
    frame: Cell<Option<i32>>,
    before_click: RefCell<Option<Option<HtmlElement>>>,
    restore_frame: Closure<dyn Fn(f64)>,
}

impl Controller {
    fn new(root: HtmlElement) -> Option<Rc<Self>> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let coarse = view.match_media("(pointer: coarse)").ok()??;
        let reduced = view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()??;
        let forced = view.match_media("(forced-colors: active)").ok()??;
        Some(Rc::new_cyclic(|weak: &Weak<Self>| {
            let state = weak.clone();
            let resize = ResizeObservation::new(&view, move |_| {
                if let Some(state) = state.upgrade() {
                    state.sync();
                }
            });
            let state = weak.clone();
            let restore_frame = Closure::own_aborting(move |_| {
                if let Some(state) = state.upgrade() {
                    state.frame.set(None);
                    state.restore_if_declined();
                }
            });
            Self {
                root,
                document,
                view,
                coarse,
                reduced,
                forced,
                resize,
                restore_frame,
                is_active: Cell::new(true),
                options: RefCell::default(),
                selected: RefCell::default(),
                settled: Cell::new(None),
                base: Cell::new(None),
                fades: RefCell::default(),
                cause: Cell::new(MotionCause::ValueChange),
                press: RefCell::default(),
                suppressed_click: Cell::new(None),
                colored: RefCell::default(),
                pressed: RefCell::default(),
                frame: Cell::new(None),
                before_click: RefCell::default(),
            }
        }))
    }

    fn measures(&self) -> Measure {
        let rect = self.root.unchecked_ref::<LayoutElement>().bounds();
        let left = number(&rect, "left");
        let top = number(&rect, "top");
        let scale_x = nonzero_scale(number(&rect, "width") / f64::from(self.root.offset_width()));
        let scale_y = nonzero_scale(number(&rect, "height") / f64::from(self.root.offset_height()));
        let boxes = self
            .options
            .borrow()
            .iter()
            .filter_map(|item| {
                let layout = item.unchecked_ref::<LayoutElement>();
                if number(&layout.client_rects(), "length") == 0.0 {
                    return None;
                }
                let rect = layout.bounds();
                let geometry = BoxGeometry {
                    x: (number(&rect, "left") - left) / scale_x,
                    y: (number(&rect, "top") - top) / scale_y,
                    width: number(&rect, "width") / scale_x,
                    height: number(&rect, "height") / scale_y,
                };
                (geometry.width > 0.0 && geometry.height > 0.0).then(|| (item.clone(), geometry))
            })
            .collect();
        Measure {
            left,
            scale_x,
            boxes,
        }
    }

    fn style(&self, name: &str, value: &str) {
        let _ = self
            .root
            .style()
            .set_property(&format!("--_segmented-{name}"), value);
    }

    fn write_box(&self, layer: &str, geometry: BoxGeometry) {
        for (key, value) in [
            ("x", geometry.x),
            ("y", geometry.y),
            ("width", geometry.width),
            ("height", geometry.height),
        ] {
            self.style(&format!("{layer}-{key}"), &format!("{value}px"));
        }
    }

    fn visual_box(&self) -> Option<BoxGeometry> {
        let base = self.base.get()?;
        let matrix = (|| {
            let style = self
                .view
                .get_computed_style_with_pseudo_elt(&self.root, "::before")
                .ok()??;
            let transform = style.get_property_value("transform").ok()?;
            if transform == "none" {
                return None;
            }
            let constructor = field(self.view.as_ref(), "DOMMatrixReadOnly")
                .dyn_into::<Function>()
                .ok()?;
            Reflect::construct(&constructor, &Array::of1(&transform.into())).ok()
        })();
        Some(matrix.map_or(base, |matrix| BoxGeometry {
            x: base.x + number(&matrix, "e"),
            y: base.y + number(&matrix, "f"),
            width: base.width * number(&matrix, "a"),
            height: base.height * number(&matrix, "d"),
        }))
    }

    fn is_reduced(&self) -> bool {
        self.reduced.matches() || theme_reduces_motion(Some(&self.root))
    }

    fn sync_fine_timing(&self, transition: Transition) {
        if !self.coarse.matches() && !self.is_reduced() && matches!(transition, Transition::Move(_))
        {
            // Read the committed destination, not the previous controller selection.
            // The transition longhands remain readable when a carry disables its property.
            let timing = self
                .options
                .borrow()
                .iter()
                .find(|item| is_selected(item))
                .and_then(|item| read_first_transition(item));
            self.style(
                "duration",
                &format!(
                    "{}ms",
                    timing.as_ref().map_or(0.0, |timing| timing.duration_ms)
                ),
            );
            self.style(
                "easing",
                timing.as_ref().map_or("linear", |timing| &timing.easing),
            );
        } else {
            let style = self.root.style();
            let _ = style.remove_property("--_segmented-duration");
            let _ = style.remove_property("--_segmented-easing");
        }
    }

    fn settle(&self, geometry: Option<BoxGeometry>, transition: Transition) {
        let is_touch_release = matches!(
            self.cause.replace(MotionCause::ValueChange),
            MotionCause::TouchRelease
        );
        // Capture the visible incoming surface before disposing an interrupted fade.
        let leaving_opacity = if matches!(transition, Transition::Fade(_)) {
            self.view
                .get_computed_style_with_pseudo_elt(&self.root, "::before")
                .ok()
                .flatten()
                .and_then(|style| style.get_property_value("opacity").ok())
                .and_then(|opacity| opacity.parse::<f64>().ok())
                .unwrap_or(1.0)
        } else {
            1.0
        };
        self.fades.borrow_mut().take();
        let _ = self.root.remove_attribute(TRANSITION);
        self.sync_fine_timing(transition);
        let _ = self
            .root
            .toggle_attribute_with_force(LENS, geometry.is_some() && !self.forced.matches());
        let _ = self
            .root
            .toggle_attribute_with_force(FADE, matches!(transition, Transition::Fade(_)));
        self.base.set(geometry);
        let Some(geometry) = geometry.filter(|_| !self.forced.matches()) else {
            return;
        };
        self.write_box("lens", geometry);
        let (transform, opacity, fade_opacity) = match transition {
            Transition::None => ("none".to_owned(), "1", "0"),
            Transition::Move(from) => (from.transform_to(geometry), "1", "0"),
            Transition::Fade(from) => {
                self.write_box("fade", from);
                self.style("transform", "none");
                self.style("opacity", "1");
                self.style("fade-opacity", "0");
                match FadeLayers::play(
                    &self.root,
                    geometry.center() - from.center(),
                    leaving_opacity,
                    is_touch_release,
                ) {
                    Ok(layers) => *self.fades.borrow_mut() = Some(layers),
                    Err(error) => report(Err(error)),
                }
                return;
            }
        };
        self.style("transform", &transform);
        self.style("opacity", opacity);
        self.style("fade-opacity", fade_opacity);
        if !matches!(transition, Transition::None) {
            // Resolve the start pose before CSS enables its token-driven transitions.
            if let Ok(Some(style)) = self
                .view
                .get_computed_style_with_pseudo_elt(&self.root, "::before")
            {
                let _ = style.get_property_value("opacity");
            }
            let _ = self.root.set_attribute(TRANSITION, "");
            self.style("transform", "none");
            self.style("opacity", "1");
            self.style("fade-opacity", "0");
        }
    }

    fn set_faces(&self, color: Option<&HtmlElement>, overlay: Option<&HtmlElement>) {
        set_face(&self.colored, color, FACE);
        set_face(&self.pressed, overlay, PRESSED);
    }

    fn clear_press(&self) {
        if let Some(held) = self.press.take()
            && held.item.has_pointer_capture(held.id)
        {
            let _ = held.item.release_pointer_capture(held.id);
        }
        let _ = self.root.remove_attribute(CARRY);
        let _ = self.root.remove_attribute(TRACKING);
        self.set_faces(None, None);
    }

    fn enabled(&self, item: &HtmlElement) -> bool {
        owns(&self.root, item)
            && self.root.get_attribute("aria-disabled").as_deref() != Some("true")
            && is_enabled(item)
    }

    fn sync(&self) {
        if !self.is_active.get() {
            return;
        }
        let next_options = items(&self.root);
        if let Some(resize) = &self.resize {
            let options = self.options.borrow();
            for item in options.iter().filter(|item| !next_options.contains(item)) {
                resize.unobserve(item);
            }
            for item in next_options.iter().filter(|item| !options.contains(item)) {
                resize.observe(item, ResizeBox::Content);
            }
        }
        let next = next_options.iter().find(|item| is_selected(item)).cloned();
        self.options.replace(next_options);
        let measures = self.measures();
        let geometry = next.as_ref().and_then(|item| measures.for_item(item));
        let selected = self.selected.borrow().clone();
        let has_changed = next != selected;
        let from = self.visual_box();
        let previous = selected
            .as_ref()
            .and_then(|item| measures.for_item(item))
            .or(self.settled.get());
        let interrupted = self
            .press
            .borrow()
            .as_ref()
            .filter(|press| {
                has_changed || (geometry.is_none() && press.carries()) || !self.enabled(&press.item)
            })
            .map(|press| press.id);
        if let Some(id) = interrupted {
            self.suppressed_click.set(Some(id));
            self.clear_press();
            if !has_changed {
                let transition = if self.is_reduced() {
                    Transition::None
                } else {
                    from.map_or(Transition::None, Transition::Move)
                };
                self.settle(geometry, transition);
            }
        }
        if self.press.borrow().is_none() && (has_changed || !same_box(geometry, self.settled.get()))
        {
            // Use the live carried surface, not the previous radio's resting box.
            let transition = if has_changed && previous.is_some() {
                if self.is_reduced() {
                    from.or(previous).map_or(Transition::None, Transition::Fade)
                } else {
                    from.map_or(Transition::None, Transition::Move)
                }
            } else {
                Transition::None
            };
            self.settle(geometry, transition);
        }
        self.selected.replace(next);
        self.settled.set(geometry);
    }

    fn pose(&self, press: &Press, client_x: f64) -> Option<HtmlElement> {
        let measures = self.measures();
        let x = measures.point(client_x);
        let Some((target, _)) = measures.nearest(x) else {
            self.set_faces(None, None);
            return None;
        };
        let base = self
            .base
            .get()
            .filter(|_| press.carries() && !self.forced.matches());
        let Some(base) = base else {
            let should_press =
                self.enabled(target) && self.selected.borrow().as_ref() != Some(target);
            self.set_faces(None, should_press.then_some(target));
            return Some(target.clone());
        };
        let (left, right) = measures.boxes.iter().fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(left, right), (_, geometry)| {
                (left.min(geometry.center()), right.max(geometry.center()))
            },
        );
        let center = (x + press.offset).max(left - 12.0).min(right + 12.0);
        let (width, height) = if matches!(press.surface, Surface::Lift) {
            (base.width + 24.0, base.height + 16.0)
        } else {
            (base.width, base.height)
        };
        let geometry = BoxGeometry {
            x: center - width / 2.0,
            y: base.y + (base.height - height) / 2.0,
            width,
            height,
        };
        self.style("transform", &geometry.transform_to(base));
        if let Some((face, geometry)) = measures.nearest(center) {
            let previous = self
                .colored
                .borrow()
                .as_ref()
                .and_then(|item| measures.for_item(item));
            if previous.is_none_or(|old| old.distance(center) - geometry.distance(center) > 4.0) {
                self.set_faces(Some(face), None);
            }
        }
        Some(target.clone())
    }

    fn pointer(&self, event: Event) {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        if event.type_() == "pointerdown" {
            self.down(pointer);
            return;
        }
        let Some(press) = self
            .press
            .borrow()
            .as_ref()
            .filter(|press| press.id == pointer.pointer_id())
            .cloned()
        else {
            return;
        };
        match event.type_().as_str() {
            "pointermove" => {
                let _ = self.root.remove_attribute(TRANSITION);
                self.pose(&press, number(pointer.as_ref(), "clientX"));
            }
            "pointerup" => self.up(pointer, &press),
            "pointercancel" | "lostpointercapture" => self.cancel(),
            _ => (),
        }
    }

    fn down(&self, event: &PointerEvent) {
        if !event.is_primary()
            || event.button() != 0
            || self.press.borrow().is_some()
            || event.default_prevented()
        {
            return;
        }
        self.suppressed_click.set(None);
        let Some(item) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest(ITEM).ok().flatten())
            .and_then(|item| item.dyn_into::<HtmlElement>().ok())
        else {
            return;
        };
        if !self.enabled(&item) {
            return;
        }
        let measures = self.measures();
        let Some(geometry) = measures.for_item(&item) else {
            return;
        };
        let carries =
            self.selected.borrow().as_ref() == Some(&item) && self.settled.get().is_some();
        let surface = if carries && self.coarse.matches() && !self.is_reduced() {
            Surface::Lift
        } else if carries {
            Surface::Carry
        } else {
            Surface::Preview
        };
        let x = number(event.as_ref(), "clientX");
        self.cancel_frame();
        let press = Press {
            id: event.pointer_id(),
            item,
            surface,
            offset: geometry.center() - measures.point(x),
        };
        self.press.replace(Some(press.clone()));
        let _ = press.item.set_pointer_capture(press.id);
        let _ = self.root.set_attribute(TRACKING, "");
        if carries {
            self.settle(Some(geometry), Transition::None);
            let _ = self.root.set_attribute(CARRY, "");
            if matches!(surface, Surface::Lift) {
                let _ = self.root.set_attribute(TRANSITION, "");
            }
        }
        self.pose(&press, x);
    }

    fn up(&self, event: &PointerEvent, press: &Press) {
        self.cause.set(if event.pointer_type() == "touch" {
            MotionCause::TouchRelease
        } else {
            MotionCause::ValueChange
        });
        let x = number(event.as_ref(), "clientX");
        let y = number(event.as_ref(), "clientY");
        let target = self.pose(press, x);
        let hit = self
            .document
            .element_from_point(x as f32, y as f32)
            .and_then(|item| item.closest(ITEM).ok().flatten());
        self.clear_press();
        // Direct taps keep their one native click. A tracked release must not
        // activate both its destination and the pointer-capture origin.
        let is_native_click = target.as_ref() == Some(&press.item)
            && hit.as_ref() == Some(&*press.item)
            && self.enabled(&press.item);
        if !is_native_click {
            self.suppressed_click.set(Some(event.pointer_id()));
        }
        let before = self.selected.borrow().clone();
        let Some(target) =
            target.filter(|target| self.enabled(target) && before.as_ref() != Some(target))
        else {
            self.restore();
            return;
        };
        if !is_native_click {
            let options = FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = target.focus_with_options(&options);
            target.click();
        }
        if !self.is_active.get() {
            return;
        }
        self.before_click.replace(Some(before));
        if let Ok(frame) = self
            .view
            .request_animation_frame(self.restore_frame.as_js_value().unchecked_ref())
        {
            self.frame.set(Some(frame));
        } else {
            self.restore_if_declined();
        }
    }

    fn cancel_frame(&self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        self.before_click.take();
    }

    fn restore_if_declined(&self) {
        if let Some(before) = self.before_click.take()
            && self.press.borrow().is_none()
            && before == *self.selected.borrow()
        {
            self.restore();
        }
    }

    fn restore(&self) {
        let settled = self.settled.get();
        let transition = self
            .visual_box()
            .filter(|&from| Some(from) != settled)
            .map_or(Transition::None, |from| {
                if self.is_reduced() {
                    Transition::Fade(from)
                } else {
                    Transition::Move(from)
                }
            });
        self.settle(settled, transition);
    }

    fn cancel(&self) {
        let id = self.press.borrow().as_ref().map(|press| press.id);
        if let Some(id) = id {
            self.suppressed_click.set(Some(id));
            self.clear_press();
            self.settle(self.settled.get(), Transition::None);
        }
    }

    fn reset(&self) {
        self.cancel();
        self.settle(self.settled.get(), Transition::None);
    }

    fn click(&self, event: Event) {
        let Some(suppressed) = self.suppressed_click.get() else {
            return;
        };
        if !event.is_trusted() || number(event.as_ref(), "detail") == 0.0 {
            return;
        }
        let id = number(event.as_ref(), "pointerId");
        if id > 0.0 && id != f64::from(suppressed) {
            return;
        }
        self.suppressed_click.set(None);
        event.prevent_default();
        event.stop_immediate_propagation();
    }

    fn key_down(&self, event: Event) {
        if self.press.borrow().is_some()
            && event
                .dyn_ref::<KeyboardEvent>()
                .is_some_and(|key| key.key() == "Escape")
            && !event.default_prevented()
        {
            event.prevent_default();
            self.cancel();
        }
    }
}

fn set_face(slot: &RefCell<Option<HtmlElement>>, item: Option<&HtmlElement>, attribute: &str) {
    if slot.borrow().as_ref() == item {
        return;
    }
    if let Some(previous) = slot.replace(item.cloned()) {
        let _ = previous.remove_attribute(attribute);
    }
    if let Some(item) = item {
        let _ = item.set_attribute(attribute, "");
    }
}

fn same_box(left: Option<BoxGeometry>, right: Option<BoxGeometry>) -> bool {
    left.is_some() && left == right
}

fn nonzero_scale(scale: f64) -> f64 {
    if scale == 0.0 || scale.is_nan() {
        1.0
    } else {
        scale
    }
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn number(value: &JsValue, name: &str) -> f64 {
    field(value, name).as_f64().unwrap_or(f64::NAN)
}
