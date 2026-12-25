use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Promise, Reflect};
use web_sys::{Document, Element, Event, HtmlElement, MediaQueryList, Window};

use super::{Insets, Rect, clamped_insets};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

const INTERACTIVE: &str = "a[href],area[href],button,input:not([type=hidden]),select,textarea,summary,label[for],[contenteditable=''],[contenteditable=true],[role=button],[role=link],[role=checkbox],[role=radio],[role=switch],[role=tab],[role=menuitem],[role=menuitemcheckbox],[role=menuitemradio],[role=treeitem],[role=combobox],[role=textbox],[role=searchbox],[role=spinbutton],[role=option],[role=slider],[tabindex]:not([tabindex='-1'])";
const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];
type Delivery = dyn Fn([f64; 4], [f64; 4]);

#[wasm_bindgen]
extern "C" {
    type LayoutElement;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &LayoutElement) -> JsValue;
    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &LayoutElement, options: &Object) -> Result<Array, JsValue>;
    type Observer;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &Observer, element: &Element, options: &JsValue) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn unobserve(this: &Observer, element: &Element);
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &Observer);
    type Settlement;
    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn settle(this: &Settlement, callback: &JsValue) -> Result<(), JsValue>;
}

thread_local! {
    static WATCHERS: RefCell<Vec<Weak<Watcher>>> = const { RefCell::new(Vec::new()) };
}

pub(crate) struct HitAreaWatch {
    watcher: Rc<Watcher>,
    target: Rc<Target>,
}

struct Target {
    element: HtmlElement,
    parent: RefCell<Option<Element>>,
    is_visible: Cell<bool>,
    is_waiting: Cell<bool>,
    authored_style: RefCell<Vec<(String, String, String)>>,
    deliver: Box<Delivery>,
}

struct Watcher {
    document: Document,
    view: Window,
    coarse: MediaQueryList,
    targets: RefCell<Vec<Rc<Target>>>,
    pending: RefCell<VecDeque<Rc<Target>>>,
    frame: Cell<Option<i32>>,
    frame_callback: Closure<dyn Fn(f64)>,
    motion_epoch: Cell<u64>,
    active: RefCell<Option<Active>>,
    _media: Option<InputSubscription>,
}

struct Active {
    resize: Option<ResizeObservation>,
    visibility: Option<Observation>,
    _mutation: Option<Observation>,
    _listeners: Vec<InputSubscription>,
}

struct Observation {
    observer: Observer,
    _callback: Closure<dyn Fn(Array)>,
}

impl Observation {
    fn new(view: &Window, name: &str, callback: impl Fn(Array) + 'static) -> Option<Self> {
        let constructor: Function = field(view.as_ref(), name).dyn_into().ok()?;
        let callback = Closure::own_aborting(callback);
        let observer = Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
            .ok()?
            .unchecked_into();
        Some(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

impl HitAreaWatch {
    pub(crate) fn new(
        element: &HtmlElement,
        deliver: impl Fn([f64; 4], [f64; 4]) + 'static,
    ) -> Option<Self> {
        let watcher = Watcher::for_document(element.owner_document()?)?;
        let target = Rc::new(Target {
            element: element.clone(),
            parent: RefCell::new(None),
            is_visible: Cell::new(true),
            is_waiting: Cell::new(false),
            authored_style: RefCell::new(authored_style(element)),
            deliver: Box::new(deliver),
        });
        watcher.targets.borrow_mut().push(target.clone());
        if watcher.coarse.matches() {
            if watcher.active.borrow().is_none() {
                watcher.change();
            } else {
                watcher.observe(&target);
                watcher.schedule();
            }
        }
        Some(Self { watcher, target })
    }

    pub(crate) fn accepts(&self, event: &Event) -> bool {
        if !self.watcher.coarse.matches() || field(event.as_ref(), "detail").as_f64() == Some(0.0) {
            return true;
        }
        let bounds = rect(&self.target.element);
        let coordinate = |name| field(event.as_ref(), name).as_f64().unwrap_or(f64::NAN);
        let x = coordinate("clientX");
        let y = coordinate("clientY");
        if contains(bounds, x, y) {
            return true;
        }
        let (insets, border) = self
            .watcher
            .read(&self.target.element, &self.watcher.candidates());
        (self.target.deliver)(insets.sides(), border);
        let (sx, sy) = scale(&self.target.element, bounds);
        contains(
            bounds.grow(Insets {
                top: insets.top * sy,
                right: insets.right * sx,
                bottom: insets.bottom * sy,
                left: insets.left * sx,
            }),
            x,
            y,
        )
    }
}

impl Drop for HitAreaWatch {
    fn drop(&mut self) {
        let watcher = &self.watcher;
        watcher
            .targets
            .borrow_mut()
            .retain(|target| !Rc::ptr_eq(target, &self.target));
        watcher
            .pending
            .borrow_mut()
            .retain(|target| !Rc::ptr_eq(target, &self.target));
        if watcher.targets.borrow().is_empty() {
            watcher.stop();
            let removed = Rc::downgrade(watcher);
            let _ = WATCHERS.try_with(|watchers| {
                watchers
                    .borrow_mut()
                    .retain(|watcher| !watcher.ptr_eq(&removed));
            });
            return;
        }
        if let Some(active) = watcher.active.borrow().as_ref()
            && let Some(visibility) = &active.visibility
        {
            visibility.observer.unobserve(&self.target.element);
        }
        watcher.unobserve_unused(&self.target.element);
        if let Some(parent) = self.target.parent.borrow().as_ref() {
            watcher.unobserve_unused(parent);
        }
    }
}

impl Watcher {
    fn for_document(document: Document) -> Option<Rc<Self>> {
        WATCHERS.with(|watchers| {
            let mut watchers = watchers.borrow_mut();
            watchers.retain(|watcher| watcher.strong_count() > 0);
            if let Some(watcher) = watchers
                .iter()
                .filter_map(Weak::upgrade)
                .find(|watcher| watcher.document == document)
            {
                return Some(watcher);
            }
            let view = document.default_view()?;
            let coarse = view.match_media("(pointer: coarse)").ok()??;
            let watcher = Rc::new_cyclic(|weak: &Weak<Self>| {
                let frame_weak = weak.clone();
                let media_weak = weak.clone();
                let media = listen_input(
                    &coarse,
                    "change",
                    move |_| {
                        if let Some(watcher) = media_weak.upgrade() {
                            watcher.change();
                        }
                        Ok(())
                    },
                    InputListenerOptions::default(),
                )
                .ok();
                Self {
                    document,
                    view,
                    coarse,
                    targets: RefCell::default(),
                    pending: RefCell::default(),
                    frame: Cell::default(),
                    active: RefCell::default(),
                    motion_epoch: Cell::default(),
                    frame_callback: Closure::own_aborting(move |_| {
                        if let Some(watcher) = frame_weak.upgrade() {
                            watcher.measure();
                        }
                    }),
                    _media: media,
                }
            });
            watchers.push(Rc::downgrade(&watcher));
            Some(watcher)
        })
    }

    fn stop(&self) {
        self.active.borrow_mut().take();
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        self.pending.borrow_mut().clear();
        self.motion_epoch
            .set(self.motion_epoch.get().wrapping_add(1));
        for target in self.targets.borrow().iter() {
            target.is_waiting.set(false);
        }
    }

    fn change(self: &Rc<Self>) {
        self.stop();
        if !self.coarse.matches() {
            for target in self.targets.borrow().iter() {
                (target.deliver)([0.0; 4], [0.0; 4]);
            }
            return;
        }
        let weak = Rc::downgrade(self);
        let resize = ResizeObservation::new(&self.view, move |_| {
            if let Some(watcher) = weak.upgrade() {
                watcher.schedule();
            }
        });
        let weak = Rc::downgrade(self);
        let visibility = Observation::new(&self.view, "IntersectionObserver", move |entries| {
            let Some(watcher) = weak.upgrade() else {
                return;
            };
            for entry in entries.iter() {
                let element = field(&entry, "target");
                if let Some(target) = watcher
                    .targets
                    .borrow()
                    .iter()
                    .find(|target| Object::is(target.element.as_ref(), &element))
                {
                    target
                        .is_visible
                        .set(field(&entry, "isIntersecting").as_bool().unwrap_or(false));
                }
            }
            watcher.schedule();
        });
        let weak = Rc::downgrade(self);
        let mutation = Observation::new(&self.view, "MutationObserver", move |records| {
            let Some(watcher) = weak.upgrade() else {
                return;
            };
            if records
                .iter()
                .any(|record| field(&record, "type").as_string().as_deref() == Some("childList"))
            {
                for target in watcher.targets.borrow().iter() {
                    watcher.track_parent(target);
                }
            }
            let mut should_schedule = false;
            for record in records.iter() {
                let node = field(&record, "target");
                if field(&record, "attributeName").as_string().as_deref() == Some("style")
                    && let Some(target) = watcher
                        .targets
                        .borrow()
                        .iter()
                        .find(|target| Object::is(target.element.as_ref(), &node))
                {
                    let next = authored_style(&target.element);
                    if *target.authored_style.borrow() == next {
                        continue;
                    }
                    *target.authored_style.borrow_mut() = next;
                }
                should_schedule = true;
            }
            if should_schedule {
                watcher.schedule();
            }
        });
        if let Some(mutation) = &mutation
            && let Some(root) = self.document.document_element()
        {
            let options = Object::new();
            for name in ["subtree", "childList", "characterData", "attributes"] {
                let _ = Reflect::set(&options, &name.into(), &JsValue::TRUE);
            }
            let names: Array = [
                "class",
                "style",
                "hidden",
                "inert",
                "role",
                "href",
                "tabindex",
                "disabled",
                "aria-disabled",
            ]
            .into_iter()
            .map(JsValue::from_str)
            .collect();
            let _ = Reflect::set(&options, &"attributeFilter".into(), &names);
            let _ = mutation.observer.observe(&root, options.as_ref());
        }
        let listeners = [
            (self.view.as_ref(), "resize", false, true),
            (self.document.as_ref(), "scroll", true, true),
            (self.document.as_ref(), "animationend", true, false),
            (self.document.as_ref(), "transitionend", true, false),
        ]
        .into_iter()
        .filter_map(
            |(target, name, is_capture, is_passive): (&JsValue, _, _, _)| {
                let weak = Rc::downgrade(self);
                listen_input(
                    target.unchecked_ref(),
                    name,
                    move |_| {
                        if let Some(watcher) = weak.upgrade() {
                            watcher.schedule();
                        }
                        Ok(())
                    },
                    InputListenerOptions {
                        is_capture,
                        is_passive,
                        ..Default::default()
                    },
                )
                .ok()
            },
        )
        .collect();
        *self.active.borrow_mut() = Some(Active {
            resize,
            visibility,
            _mutation: mutation,
            _listeners: listeners,
        });
        for target in self.targets.borrow().iter() {
            self.observe(target);
        }
        self.schedule();
    }

    fn observe(&self, target: &Target) {
        if let Some(active) = self.active.borrow().as_ref() {
            if let Some(resize) = &active.resize {
                resize.observe(&target.element, ResizeBox::Content);
            }
            if let Some(visibility) = &active.visibility {
                let _ = visibility
                    .observer
                    .observe(&target.element, &JsValue::UNDEFINED);
            }
        }
        self.track_parent(target);
    }

    fn track_parent(&self, target: &Target) {
        let parent = target.element.parent_element();
        let previous = target.parent.replace(parent.clone());
        if let Some(active) = self.active.borrow().as_ref()
            && let Some(resize) = &active.resize
            && let Some(parent) = &parent
        {
            resize.observe(parent, ResizeBox::Content);
        }
        if let Some(previous) = previous.filter(|previous| Some(previous) != parent.as_ref()) {
            self.unobserve_unused(&previous);
        }
    }

    fn unobserve_unused(&self, element: &Element) {
        if !self.targets.borrow().iter().any(|target| {
            target.element.unchecked_ref::<Element>() == element
                || target.parent.borrow().as_ref() == Some(element)
        }) && let Some(active) = self.active.borrow().as_ref()
            && let Some(resize) = &active.resize
        {
            resize.unobserve(element);
        }
    }

    fn schedule(&self) {
        if !self.coarse.matches() {
            return;
        }
        let mut pending = self.pending.borrow_mut();
        for target in self.targets.borrow().iter() {
            if !pending.iter().any(|queued| Rc::ptr_eq(queued, target)) {
                pending.push_back(target.clone());
            }
        }
        if !pending.is_empty() {
            self.request_frame();
        }
    }

    fn request_frame(&self) {
        if self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.frame_callback.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn measure(self: &Rc<Self>) {
        self.frame.set(None);
        if !self.coarse.matches() || self.pending.borrow().is_empty() {
            return;
        }
        let candidates = self.candidates();
        let start = self.now();
        let mut results = Vec::new();
        while results.is_empty() || self.now() - start <= 4.0 {
            let target = self.pending.borrow_mut().pop_front();
            let Some(target) = target else {
                break;
            };
            if !target.is_visible.get() || self.visible_rect(&target.element).is_none() {
                continue;
            }
            let moving = moving_animations(&target.element);
            if moving.length() > 0 && self.wait_for_motion(&target, moving) {
                continue;
            }
            let (insets, border) = self.read(&target.element, &candidates);
            results.push((target, insets, border));
        }
        for (target, insets, border) in results {
            (target.deliver)(insets.sides(), border);
        }
        if !self.pending.borrow().is_empty() {
            self.request_frame();
        }
    }

    fn wait_for_motion(self: &Rc<Self>, target: &Rc<Target>, moving: Array) -> bool {
        if target.is_waiting.replace(true) {
            return true;
        }
        let watcher = Rc::downgrade(self);
        let waiting = Rc::downgrade(target);
        let epoch = self.motion_epoch.get();
        let done = Closure::<dyn FnMut()>::once_aborting(move || {
            if let (Some(watcher), Some(target)) = (watcher.upgrade(), waiting.upgrade())
                && watcher.motion_epoch.get() == epoch
            {
                target.is_waiting.set(false);
                watcher.schedule();
            }
        })
        .into_js_value();
        let attached = Promise::all_settled(moving.as_ref())
            .unchecked_ref::<Settlement>()
            .settle(&done)
            .is_ok();
        if !attached {
            target.is_waiting.set(false);
        }
        attached
    }

    fn now(&self) -> f64 {
        call(&field(self.view.as_ref(), "performance"), "now")
            .as_f64()
            .unwrap_or_else(web_sys::js_sys::Date::now)
    }

    fn visible_rect(&self, element: &Element) -> Option<Rect> {
        let bounds = rect(element);
        let css = self.view.get_computed_style(element).ok()??;
        (element.is_connected()
            && bounds.right > bounds.left
            && bounds.bottom > bounds.top
            && css.get_property_value("visibility").as_deref() == Ok("visible")
            && css.get_property_value("display").as_deref() != Ok("none"))
        .then_some(bounds)
    }

    fn candidates(&self) -> Vec<(Element, Rect)> {
        let Ok(nodes) = self.document.query_selector_all(INTERACTIVE) else {
            return Vec::new();
        };
        (0..nodes.length())
            .filter_map(|index| {
                let element = nodes.item(index)?.dyn_into::<Element>().ok()?;
                let bounds = self.visible_rect(&element)?;
                Some((element, bounds))
            })
            .collect()
    }

    fn read(&self, element: &HtmlElement, candidates: &[(Element, Rect)]) -> (Insets, [f64; 4]) {
        let bounds = rect(element);
        let (sx, sy) = scale(element, bounds);
        let layout = |rect: Rect| Rect {
            left: bounds.left + (rect.left - bounds.left) / sx,
            right: bounds.left + (rect.right - bounds.left) / sx,
            top: bounds.top + (rect.top - bounds.top) / sy,
            bottom: bounds.top + (rect.bottom - bounds.top) / sy,
        };
        let neighbours = candidates
            .iter()
            .filter(|(candidate, _)| {
                candidate != element.unchecked_ref::<Element>()
                    && !candidate.contains(Some(element))
                    && !element.contains(Some(candidate))
            })
            .map(|(_, bounds)| layout(*bounds));
        let css = self.view.get_computed_style(element).ok().flatten();
        let border = SIDES.map(|side| {
            css.as_ref()
                .and_then(|css| {
                    let width = css
                        .get_property_value(&format!("border-{side}-width"))
                        .ok()?;
                    width.trim_end_matches("px").parse().ok()
                })
                .unwrap_or_default()
        });
        (clamped_insets(layout(bounds), neighbours), border)
    }
}

fn authored_style(element: &HtmlElement) -> Vec<(String, String, String)> {
    let style = element.style();
    let mut values: Vec<_> = (0..style.length())
        .map(|index| style.item(index))
        .filter(|name| {
            !name
                .strip_prefix("--astryx-hit-inset-")
                .or_else(|| name.strip_prefix("--_hit-border-"))
                .is_some_and(|side| SIDES.contains(&side))
        })
        .map(|name| {
            let value = style.get_property_value(&name).unwrap_or_default();
            let priority = style.get_property_priority(&name);
            (name, value, priority)
        })
        .collect();
    values.sort_unstable();
    values
}

fn moving_animations(element: &Element) -> Array {
    let Some(parent) = element.parent_element() else {
        return Array::new();
    };
    let options = Object::new();
    let _ = Reflect::set(&options, &"subtree".into(), &JsValue::TRUE);
    parent
        .unchecked_ref::<LayoutElement>()
        .animations(&options)
        .unwrap_or_default()
        .iter()
        .filter(|animation| {
            matches!(
                field(animation, "playState").as_string().as_deref(),
                Some("running" | "paused")
            ) && field(
                &call(&field(animation, "effect"), "getComputedTiming"),
                "endTime",
            )
            .as_f64()
            .is_some_and(f64::is_finite)
        })
        .map(|animation| field(&animation, "finished"))
        .collect()
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn call(value: &JsValue, name: &str) -> JsValue {
    field(value, name)
        .dyn_into::<Function>()
        .ok()
        .and_then(|method| method.call0(value).ok())
        .unwrap_or(JsValue::UNDEFINED)
}

fn rect(element: &Element) -> Rect {
    let bounds = element.unchecked_ref::<LayoutElement>().bounds();
    let edge = |side| field(&bounds, side).as_f64().unwrap_or_default();
    Rect {
        left: edge("left"),
        right: edge("right"),
        top: edge("top"),
        bottom: edge("bottom"),
    }
}

fn scale(element: &HtmlElement, bounds: Rect) -> (f64, f64) {
    let valid = |value: f64| {
        if value.is_finite() && value != 0.0 {
            value
        } else {
            1.0
        }
    };
    (
        valid((bounds.right - bounds.left) / f64::from(element.offset_width())),
        valid((bounds.bottom - bounds.top) / f64::from(element.offset_height())),
    )
}

fn contains(bounds: Rect, x: f64, y: f64) -> bool {
    x >= bounds.left && x <= bounds.right && y >= bounds.top && y <= bounds.bottom
}
