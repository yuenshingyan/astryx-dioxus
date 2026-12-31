//! Browser operations for the Layer owner, including cross-document values.

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Promise, Reflect};
use web_sys::{CssStyleDeclaration, Document, Element, Event, Window};

use crate::layer::popover_operations::run_popover_operation;
use crate::utils::node_type::{is_dialog_shown, is_html_element};

#[wasm_bindgen]
extern "C" {
    type NativeElement;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativeElement) -> JsValue;
    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &NativeElement) -> JsValue;
}

#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

pub(super) fn field(value: &JsValue, key: &str) -> JsValue {
    Reflect::get(value, &key.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(super) fn method(value: &JsValue, key: &str) -> Option<Function> {
    field(value, key).dyn_into().ok()
}

pub(super) fn style(element: &Element) -> Result<CssStyleDeclaration, JsValue> {
    let style = Reflect::get(element, &"style".into())?;
    // A realm-local instanceof rejects an iframe's otherwise valid style.
    if method(&style, "getPropertyValue").is_none() || method(&style, "setProperty").is_none() {
        return Err(JsValue::from_str(
            "layer element has no inline style declaration",
        ));
    }
    Ok(style.unchecked_into())
}

pub(super) fn rect(element: &Element) -> Rect {
    let bounds = element.unchecked_ref::<NativeElement>().bounds();
    let number = |name| field(&bounds, name).as_f64().unwrap_or_default();
    Rect {
        left: number("left"),
        right: number("right"),
        top: number("top"),
        bottom: number("bottom"),
    }
}

pub(super) fn has_box(element: &Element) -> bool {
    field(
        &element.unchecked_ref::<NativeElement>().client_rects(),
        "length",
    )
    .as_f64()
    .is_some_and(|length| length > 0.0)
}

pub(super) fn anchor_ready(element: &Element) -> bool {
    has_box(element)
        && element
            .closest("dialog")
            .ok()
            .flatten()
            .is_none_or(|dialog| is_dialog_shown(&dialog))
}

pub(super) fn closed_dialog_with_box(element: &Element) -> bool {
    has_box(element)
        && element
            .closest("dialog")
            .ok()
            .flatten()
            .is_some_and(|dialog| !is_dialog_shown(&dialog))
}

pub(super) fn is_open(element: &Element) -> bool {
    element.matches(":popover-open").unwrap_or(false)
        || element.has_attribute("data-layer-fallback-open")
}

pub(super) fn show(element: &Element, anchor: Option<&Element>) -> Result<(), JsValue> {
    let Some(show) = method(element, "showPopover") else {
        style(element)?.set_property("display", "block")?;
        return element.set_attribute("data-layer-fallback-open", "");
    };
    let options = Object::new();
    if let Some(anchor) = anchor.filter(|anchor| is_html_element(anchor.as_ref())) {
        Reflect::set(&options, &"source".into(), anchor)?;
    }
    if let Some(document) = element.owner_document() {
        run_popover_operation(&document, || show.call1(element, &options)).map(|_| ())
    } else {
        show.call1(element, &options).map(|_| ())
    }
}

pub(super) fn hide(element: &Element) -> Result<(), JsValue> {
    if let Some(hide) = method(element, "hidePopover") {
        if !element.matches(":popover-open").unwrap_or(false) {
            return Ok(());
        }
        if let Some(document) = element.owner_document() {
            run_popover_operation(&document, || hide.call0(element)).map(|_| ())
        } else {
            hide.call0(element).map(|_| ())
        }
    } else {
        style(element)?.set_property("display", "none")?;
        element.remove_attribute("data-layer-fallback-open")
    }
}

pub(super) fn computed(element: &Element) -> Option<CssStyleDeclaration> {
    element
        .owner_document()?
        .default_view()?
        .get_computed_style(element)
        .ok()
        .flatten()
}

pub(super) fn animation_names(element: &Element) -> String {
    computed(element)
        .and_then(|style| style.get_property_value("animation-name").ok())
        .filter(|names| !names.is_empty())
        .unwrap_or_else(|| "none".to_owned())
}

pub(super) fn close_keeps_shown(element: &Element) -> bool {
    let Some(style) = computed(element) else {
        return false;
    };
    let list = |name| {
        style
            .get_property_value(name)
            .unwrap_or_default()
            .split(',')
            .map(|value| value.trim().to_owned())
            .collect::<Vec<_>>()
    };
    let properties = list("transition-property");
    let behaviors = list("transition-behavior");
    let durations = list("transition-duration");
    let delays = list("transition-delay");
    if behaviors.is_empty() || durations.is_empty() || delays.is_empty() {
        return false;
    }
    properties.iter().enumerate().any(|(index, name)| {
        matches!(name.as_str(), "display" | "all")
            && behaviors[index % behaviors.len()] == "allow-discrete"
            && time(&durations[index % durations.len()])
                + time(&delays[index % delays.len()]).max(0.0)
                > 0.0
    })
}

fn time(value: &str) -> f64 {
    let (number, multiplier) = if let Some(number) = value.strip_suffix("ms") {
        (number, 0.001)
    } else {
        (value.strip_suffix('s').unwrap_or(value), 1.0)
    };
    number
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .unwrap_or_default()
        * multiplier
}

pub(super) fn animations(value: &JsValue, subtree: bool) -> Array {
    let Some(get) = method(value, "getAnimations") else {
        return Array::new();
    };
    let options = Object::new();
    let _ = Reflect::set(&options, &"subtree".into(), &subtree.into());
    get.call1(value, &options)
        .ok()
        .filter(Array::is_array)
        .map(|value| Array::from(&value))
        .unwrap_or_default()
}

pub(super) fn ends_on_its_own(animation: &JsValue) -> bool {
    if field(animation, "playState").as_string().as_deref() != Some("running") {
        return false;
    }
    let effect = field(animation, "effect");
    let end_time = method(&effect, "getComputedTiming")
        .and_then(|get| get.call0(&effect).ok())
        .map(|timing| field(&timing, "endTime"));
    !end_time.is_some_and(|time| time.as_f64() == Some(f64::INFINITY))
}

pub(super) fn after_animations(
    animations: &Array,
    callback: impl FnOnce() + 'static,
) -> Result<(), JsValue> {
    let promises = Array::new();
    for animation in animations.iter() {
        promises.push(&field(&animation, "finished"));
    }
    let settled = Promise::all_settled(&promises);
    let callback = Closure::<dyn FnMut(JsValue)>::once_aborting(move |_| callback());
    let callback = callback.into_js_value();
    let then = Reflect::get(&settled, &"then".into())?.dyn_into::<Function>()?;
    then.call2(&settled, &callback, &callback).map(|_| ())
}

pub(super) fn toggle_state(event: &Event) -> Option<String> {
    field(event, "newState").as_string()
}

pub(super) fn invalid_state(error: &JsValue) -> bool {
    field(error, "name").as_string().as_deref() == Some("InvalidStateError")
}

pub(super) struct Frame {
    view: Window,
    id: i32,
    _callback: Closure<dyn FnMut(f64)>,
}

impl Frame {
    pub fn new(view: &Window, callback: impl FnOnce() + 'static) -> Result<Self, JsValue> {
        let callback = Closure::<dyn FnMut(f64)>::once_aborting(move |_| callback());
        let id = view.request_animation_frame(callback.as_ref().unchecked_ref())?;
        Ok(Self {
            view: view.clone(),
            id,
            _callback: callback,
        })
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        let _ = self.view.cancel_animation_frame(self.id);
    }
}

pub(super) fn layout_available(document: &Document) -> bool {
    document
        .default_view()
        .is_some_and(|view| method(&view, "ResizeObserver").is_some())
        && method(document, "getAnimations").is_some()
}
