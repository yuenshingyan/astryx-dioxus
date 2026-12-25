use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, Event, HtmlElement, MouseEvent, Node, Window};

use super::super::geometry::{Bounds, Point, Size};
use crate::utils::node_type::{is_element, is_node};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type StageElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn rect(this: &StageElement) -> Rect;

    type Rect;
    #[wasm_bindgen(method, structural, getter)]
    fn left(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn top(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn width(this: &Rect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn height(this: &Rect) -> f64;

    #[derive(Clone, PartialEq)]
    #[wasm_bindgen(extends = HtmlElement, extends = Element)]
    pub(super) type StageImage;

    #[wasm_bindgen(method, structural, getter, js_name = naturalWidth)]
    fn natural_width(this: &StageImage) -> f64;
    #[wasm_bindgen(method, structural, getter, js_name = naturalHeight)]
    fn natural_height(this: &StageImage) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn style(this: &StageImage) -> Style;

    type Style;
    #[wasm_bindgen(method, structural, getter)]
    fn direction(this: &Style) -> String;
    #[wasm_bindgen(method, structural, setter)]
    fn set_transform(this: &Style, value: &str);

    #[wasm_bindgen(extends = Window)]
    type StageWindow;

    #[wasm_bindgen(method, structural, catch, js_name = getComputedStyle)]
    fn computed_style(this: &StageWindow, element: &Element) -> Result<Option<Style>, JsValue>;
    #[wasm_bindgen(method, structural, getter)]
    fn performance(this: &StageWindow) -> Clock;
    #[wasm_bindgen(method, structural, catch, js_name = matchMedia)]
    fn match_media(this: &StageWindow, query: &str) -> Result<MotionQuery, JsValue>;

    type Clock;
    #[wasm_bindgen(method, structural)]
    fn now(this: &Clock) -> f64;

    pub(super) type MotionQuery;
    #[wasm_bindgen(method, structural, getter)]
    pub(super) fn matches(this: &MotionQuery) -> bool;

    #[wasm_bindgen(extends = MouseEvent, extends = Event)]
    pub(super) type StageWheelEvent;
    #[wasm_bindgen(method, structural, getter, js_name = deltaMode)]
    pub(super) fn delta_mode(this: &StageWheelEvent) -> u32;
    #[wasm_bindgen(method, structural, getter, js_name = deltaX)]
    pub(super) fn delta_x(this: &StageWheelEvent) -> f64;
    #[wasm_bindgen(method, structural, getter, js_name = deltaY)]
    pub(super) fn delta_y(this: &StageWheelEvent) -> f64;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn bounds(element: &Element) -> Bounds {
    let rect = element.unchecked_ref::<StageElement>().rect();
    Bounds {
        origin: Point::new(rect.left(), rect.top()),
        size: Size {
            width: rect.width(),
            height: rect.height(),
        },
    }
}

pub(super) fn natural_size(image: &StageImage) -> Size {
    Size {
        width: image.natural_width(),
        height: image.natural_height(),
    }
}

pub(super) fn transform(image: &StageImage, value: &str) {
    image.style().set_transform(value);
}

pub(super) fn is_rtl(view: &Window, stage: &Element) -> bool {
    view.unchecked_ref::<StageWindow>()
        .computed_style(stage)
        .ok()
        .flatten()
        .is_some_and(|style| style.direction() == "rtl")
}

pub(super) fn now(view: &Window) -> f64 {
    view.unchecked_ref::<StageWindow>().performance().now()
}

pub(super) fn reduced_motion(view: &Window) -> Option<MotionQuery> {
    view.unchecked_ref::<StageWindow>()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
}

pub(super) fn target_element(event: &Event) -> Option<Element> {
    let target = event.target()?;
    is_element(target.as_ref()).then(|| target.unchecked_into())
}

pub(super) fn target_node(event: &Event) -> Option<Node> {
    let target = event.target()?;
    is_node(target.as_ref()).then(|| target.unchecked_into())
}

pub(super) fn point(event: &Event) -> Option<Point> {
    // MouseEvent's stable web-sys getters round the same coordinates to i32.
    Some(Point::new(
        field(event.as_ref(), "clientX").as_f64()?,
        field(event.as_ref(), "clientY").as_f64()?,
    ))
}

pub(super) fn fires_touch_events(event: &MouseEvent) -> bool {
    field(
        &field(event.as_ref(), "sourceCapabilities"),
        "firesTouchEvents",
    )
    .as_bool()
        == Some(true)
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(super) struct MediaObservation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl MediaObservation {
    pub(super) fn new(
        view: &Window,
        stage: &Element,
        callback: impl Fn() + 'static,
    ) -> Result<Self, JsValue> {
        let constructor = field(view.as_ref(), "MutationObserver").dyn_into::<Function>()?;
        let callback = Closure::own_aborting(callback);
        let options = Object::new();
        for name in ["childList", "attributes"] {
            Reflect::set(options.as_ref(), &name.into(), &JsValue::TRUE)?;
        }
        let attributes = Array::of2(&"data-zoom".into(), &"data-media-key".into());
        Reflect::set(
            options.as_ref(),
            &"attributeFilter".into(),
            attributes.as_ref(),
        )?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?.unchecked_into();
        observer.observe(stage, &options)?;
        Ok(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for MediaObservation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
