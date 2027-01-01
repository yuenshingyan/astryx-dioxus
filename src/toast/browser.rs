//! Browser resource bindings for the inline and hosted toast controllers.

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Date, Function, Object, Reflect};
use web_sys::{Element, Event, EventTarget, HtmlElement, Window};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type ListenerTarget;
    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn listen_with_options(
        this: &ListenerTarget,
        name: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;
}

pub(super) fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(super) fn now(view: &Window) -> f64 {
    let clock = field(view.as_ref(), "performance");
    field(&clock, "now")
        .dyn_into::<Function>()
        .ok()
        .and_then(|now| now.call0(&clock).ok()?.as_f64())
        .unwrap_or_else(Date::now)
}

pub(super) fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

pub(super) fn elements(root: &Element, selector: &str) -> impl Iterator<Item = Element> + use<> {
    let nodes = root.query_selector_all(selector).ok();
    (0..nodes.as_ref().map_or(0, |nodes| nodes.length()))
        .filter_map(move |index| nodes.as_ref()?.item(index)?.dyn_into().ok())
}

pub(super) fn popover(element: &HtmlElement, should_show: bool) {
    let method = if should_show {
        "showPopover"
    } else {
        "hidePopover"
    };
    if !element.has_attribute("popover")
        || !field(element.as_ref(), method).is_function()
        || matches(element, ":popover-open") == should_show
    {
        return;
    }
    let _ = if should_show {
        element.show_popover()
    } else {
        element.hide_popover()
    };
}

pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn Fn(Event)>,
}

impl Listener {
    pub(super) fn new(
        target: &EventTarget,
        name: &'static str,
        passive: Option<bool>,
        handler: impl Fn(Event) + 'static,
    ) -> Result<Self, JsValue> {
        let callback = Closure::own_aborting(handler);
        let function = callback.as_js_value().unchecked_ref();
        if let Some(is_passive) = passive {
            let options = Object::new();
            Reflect::set(&options, &"passive".into(), &is_passive.into())?;
            target
                .unchecked_ref::<ListenerTarget>()
                .listen_with_options(name, function, &options)?;
        } else {
            target.add_event_listener_with_callback(name, function)?;
        }
        Ok(Self {
            target: target.clone(),
            name,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
        );
    }
}

pub(super) struct Observation {
    native: MutationObserver,
    _callback: Closure<dyn Fn(Array)>,
}

impl Observation {
    pub(super) fn new(
        view: &Window,
        target: &Element,
        filter: &[&str],
        child_list: bool,
        subtree: bool,
        handler: impl Fn(Array) + 'static,
    ) -> Result<Self, JsValue> {
        let constructor: Function = field(view.as_ref(), "MutationObserver").dyn_into()?;
        let callback = Closure::own_aborting(handler);
        let native: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))?.unchecked_into();
        let options = Object::new();
        for (key, value) in [
            ("attributes", true),
            ("childList", child_list),
            ("subtree", subtree),
        ] {
            Reflect::set(&options, &key.into(), &value.into())?;
        }
        let filter: Array = filter.iter().map(|name| JsValue::from_str(name)).collect();
        Reflect::set(&options, &"attributeFilter".into(), filter.as_ref())?;
        native.observe(target, &options)?;
        Ok(Self {
            native,
            _callback: callback,
        })
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

pub(super) struct Timeout {
    view: Window,
    handle: i32,
    _callback: Closure<dyn Fn()>,
}

impl Timeout {
    pub(super) fn new(view: &Window, ms: f64, handler: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::own_aborting(handler);
        // setTimeout converts the delay to a signed Web IDL long, not a saturated integer.
        let ms = ms.trunc().rem_euclid(f64::from(u32::MAX) + 1.0) as u32 as i32;
        let handle = view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_js_value().unchecked_ref(),
                ms,
            )
            .ok()?;
        Some(Self {
            view: view.clone(),
            handle,
            _callback: callback,
        })
    }
}

impl Drop for Timeout {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}
