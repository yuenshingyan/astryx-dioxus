use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element, Event, EventTarget, HtmlElement, MouseEvent, Node, Window};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

#[wasm_bindgen]
extern "C" {
    type MenuElement;
    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show(this: &MenuElement, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = hidePopover)]
    fn hide(this: &MenuElement) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &MenuElement) -> Rect;
    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &MenuElement) -> JsValue;
    #[wasm_bindgen(method, structural, js_name = scrollIntoView)]
    fn scroll(this: &MenuElement, options: &Object);

    pub(crate) type Rect;
    #[wasm_bindgen(method, structural, getter)]
    pub(crate) fn left(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    pub(crate) fn right(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    pub(crate) fn top(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    pub(crate) fn bottom(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    pub(crate) fn width(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    pub(crate) fn height(this: &Rect) -> f64;

    type HitDocument;
    #[wasm_bindgen(method, structural, js_name = elementFromPoint)]
    fn hit(this: &HitDocument, x: f64, y: f64) -> Option<Element>;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, node: &Node, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(crate) fn field(object: &JsValue, name: &str) -> JsValue {
    Reflect::get(object, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn set_field(object: &Object, name: &str, value: &JsValue) {
    let _ = Reflect::set(object.as_ref(), &name.into(), value);
}

pub(crate) fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

pub(crate) fn closest(element: &Element, selector: &str) -> Option<Element> {
    element.closest(selector).ok().flatten()
}

pub(crate) fn query(element: &Element, selector: &str) -> Option<Element> {
    element.query_selector(selector).ok().flatten()
}

pub(crate) fn query_html(element: &Element, selector: &str) -> Vec<HtmlElement> {
    let Ok(nodes) = element.query_selector_all(selector) else {
        return Vec::new();
    };
    (0..nodes.length())
        .filter_map(|index| nodes.item(index)?.dyn_into().ok())
        .collect()
}

pub(crate) fn children(element: &Element) -> impl Iterator<Item = Element> {
    std::iter::successors(element.first_element_child(), Element::next_element_sibling)
}

pub(crate) fn html(element: &Element) -> Option<&HtmlElement> {
    element.dyn_ref()
}

pub(crate) fn target(event: &Event) -> Option<Element> {
    event.target()?.dyn_into().ok()
}

pub(crate) fn contains(parent: &Element, node: Option<&Element>) -> bool {
    node.is_some_and(|node| parent.contains(Some(node)))
}

pub(crate) fn attr(element: &Element, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        let _ = element.set_attribute(key, value);
    } else {
        let _ = element.remove_attribute(key);
    }
}

pub(crate) fn flag(element: &Element, name: &str, is_set: bool) {
    if element.has_attribute(name) != is_set {
        attr(element, name, is_set.then_some(""));
    }
}

pub(crate) fn style(element: &Element, name: &str, value: Option<&str>) {
    if let Some(element) = html(element) {
        let style = element.style();
        if let Some(value) = value {
            let _ = style.set_property(name, value);
        } else {
            let _ = style.remove_property(name);
        }
    }
}

pub(crate) fn computed(element: &Element, name: &str) -> Option<String> {
    element
        .owner_document()?
        .default_view()?
        .get_computed_style(element)
        .ok()??
        .get_property_value(name)
        .ok()
}

pub(crate) fn supports(view: &Window, name: &str, value: &str) -> bool {
    let css = field(view.as_ref(), "CSS");
    field(&css, "supports")
        .dyn_into::<Function>()
        .ok()
        .and_then(|method| method.call2(&css, &name.into(), &value.into()).ok())
        .and_then(|result| result.as_bool())
        .unwrap_or(false)
}

pub(crate) fn has_rects(element: &Element) -> bool {
    field(
        &element.unchecked_ref::<MenuElement>().client_rects(),
        "length",
    )
    .as_f64()
    .is_some_and(|length| length > 0.0)
}

pub(crate) fn rect(element: &Element) -> Rect {
    element.unchecked_ref::<MenuElement>().bounds()
}

pub(crate) fn mouse_point(event: &MouseEvent) -> (f64, f64) {
    // The stable generated MouseEvent bindings round coordinates to integers.
    let coordinate = |name| field(event.as_ref(), name).as_f64().unwrap_or_default();
    (coordinate("clientX"), coordinate("clientY"))
}

pub(crate) fn hit_test(document: &Document, event: &MouseEvent) -> Option<Element> {
    let (x, y) = mouse_point(event);
    document.unchecked_ref::<HitDocument>().hit(x, y)
}

pub(crate) fn point_within(element: &Element, x: f64, y: f64) -> bool {
    let rect = rect(element);
    x >= rect.left() && x < rect.right() && y >= rect.top() && y < rect.bottom()
}

pub(crate) fn supports_popover(element: &Element) -> bool {
    field(element.as_ref(), "showPopover").is_function()
}

pub(crate) fn is_open(element: &Element) -> bool {
    matches(element, ":popover-open")
}

pub(crate) fn show(element: &Element, source: &Element) -> bool {
    let options = Object::new();
    set_field(&options, "source", source.as_ref());
    element
        .unchecked_ref::<MenuElement>()
        .show(&options)
        .is_ok()
        && is_open(element)
}

pub(crate) fn hide(element: &Element) {
    if is_open(element) {
        let _ = element.unchecked_ref::<MenuElement>().hide();
    }
}

pub(crate) fn scroll_nearest(element: &Element) {
    let options = Object::new();
    set_field(&options, "block", &"nearest".into());
    set_field(&options, "inline", &"nearest".into());
    element.unchecked_ref::<MenuElement>().scroll(&options);
}

pub(crate) fn now(view: &Window) -> f64 {
    let performance = field(view.as_ref(), "performance");
    field(&performance, "now")
        .dyn_into::<Function>()
        .ok()
        .and_then(|method| method.call0(&performance).ok())
        .and_then(|result| result.as_f64())
        .unwrap_or_default()
}

pub(crate) fn listen(
    target: &EventTarget,
    name: &str,
    is_capture: bool,
    is_passive: bool,
    callback: impl Fn(Event) + 'static,
) -> Option<InputSubscription> {
    listen_input(
        target,
        name,
        move |event| {
            callback(event);
            Ok(())
        },
        InputListenerOptions {
            is_capture,
            is_passive,
            ..Default::default()
        },
    )
    .ok()
}

pub(crate) struct Observation {
    native: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Observation {
    pub(crate) fn new(view: &Window, callback: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        let constructor = field(view.as_ref(), "MutationObserver")
            .dyn_into::<Function>()
            .ok()?;
        let native = Reflect::construct(&constructor, &Array::of1(callback.as_ref()))
            .ok()?
            .unchecked_into();
        Some(Self {
            native,
            _callback: callback,
        })
    }

    pub(crate) fn watch(
        &self,
        node: &Node,
        is_subtree: bool,
        has_children: bool,
        attributes: &[&str],
    ) {
        let options = Object::new();
        set_field(&options, "subtree", &is_subtree.into());
        set_field(&options, "childList", &has_children.into());
        if !attributes.is_empty() {
            let names: Array = attributes
                .iter()
                .map(|name| JsValue::from_str(name))
                .collect();
            set_field(&options, "attributes", &JsValue::TRUE);
            set_field(&options, "attributeFilter", names.as_ref());
        }
        let _ = self.native.observe(node, &options);
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

enum Scheduled {
    Timeout(i32),
    Frame(i32),
}

pub(crate) struct Timer {
    view: Window,
    scheduled: Scheduled,
    _callback: Rc<Closure<dyn Fn()>>,
}

impl Timer {
    pub(crate) fn new(view: &Window, delay: i32, callback: impl Fn() + 'static) -> Option<Self> {
        Self::schedule(view, Some(delay), callback)
    }

    pub(crate) fn frame(view: &Window, callback: impl Fn() + 'static) -> Option<Self> {
        Self::schedule(view, None, callback)
    }

    fn schedule(view: &Window, delay: Option<i32>, callback: impl Fn() + 'static) -> Option<Self> {
        // Keep callbacks alive while they run, even when they release their own timer.
        let closure: Rc<Closure<dyn Fn()>> =
            Rc::new_cyclic(|weak: &std::rc::Weak<Closure<dyn Fn()>>| {
                let weak = weak.clone();
                Closure::own_aborting(move || {
                    let _running = weak.upgrade();
                    callback();
                })
            });
        let function = closure.as_ref().as_ref().unchecked_ref();
        let scheduled = if let Some(delay) = delay {
            Scheduled::Timeout(
                view.set_timeout_with_callback_and_timeout_and_arguments_0(function, delay)
                    .ok()?,
            )
        } else {
            Scheduled::Frame(view.request_animation_frame(function).ok()?)
        };
        Some(Self {
            view: view.clone(),
            scheduled,
            _callback: closure,
        })
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        match self.scheduled {
            Scheduled::Timeout(id) => self.view.clear_timeout_with_handle(id),
            Scheduled::Frame(id) => {
                let _ = self.view.cancel_animation_frame(id);
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct InertPeers(Vec<HtmlElement>);

impl InertPeers {
    pub(crate) fn engage(&mut self, element: &Element, document: &Document) {
        if !self.0.is_empty() {
            return;
        }
        let body = document.body();
        let mut node = element.clone();
        while let Some(parent) = node.parent_element() {
            if body.as_ref().is_some_and(|body| **body == node) {
                break;
            }
            for sibling in children(&parent).filter(|sibling| sibling != &node) {
                if let Some(sibling) = html(&sibling).filter(|sibling| !sibling.inert()) {
                    sibling.set_inert(true);
                    self.0.push(sibling.clone());
                }
            }
            node = parent;
        }
    }
}

impl Drop for InertPeers {
    fn drop(&mut self) {
        for peer in &self.0 {
            peer.set_inert(false);
        }
    }
}
