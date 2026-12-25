use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{EventTarget, Window};

// These platform interfaces are not part of the project's web-sys feature set.
#[wasm_bindgen]
extern "C" {
    pub(super) type TouchEvent;
    pub(super) type TouchList;
    pub(super) type Touch;
    pub(super) type ClockWindow;
    pub(super) type Performance;
    pub(super) type ListenerTarget;

    #[wasm_bindgen(js_name = Object)]
    pub(super) type ListenerOptions;

    #[wasm_bindgen(constructor)]
    pub(super) fn new() -> ListenerOptions;

    #[wasm_bindgen(method, setter = "capture", structural)]
    pub(super) fn set_capture(this: &ListenerOptions, is_capture: bool);

    #[wasm_bindgen(method, setter = "passive", structural)]
    pub(super) fn set_passive(this: &ListenerOptions, is_passive: bool);

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn add_with_options(
        this: &ListenerTarget,
        name: &str,
        callback: &JsValue,
        options: &ListenerOptions,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn touches(this: &TouchEvent) -> Option<TouchList>;

    #[wasm_bindgen(method, getter, structural, js_name = changedTouches)]
    pub(super) fn changed_touches(this: &TouchEvent) -> Option<TouchList>;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn view(this: &TouchEvent) -> Option<Window>;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn length(this: &TouchList) -> u32;

    #[wasm_bindgen(method, structural)]
    pub(super) fn item(this: &TouchList, index: u32) -> Option<Touch>;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn identifier(this: &Touch) -> i32;

    #[wasm_bindgen(method, getter, structural, js_name = clientX)]
    pub(super) fn client_x(this: &Touch) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = clientY)]
    pub(super) fn client_y(this: &Touch) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn performance(this: &ClockWindow) -> Option<Performance>;

    #[wasm_bindgen(method, structural)]
    pub(super) fn now(this: &Performance) -> f64;
}

impl ListenerTarget {
    pub(super) fn add_capture_listener(
        target: &EventTarget,
        name: &str,
        callback: &JsValue,
    ) -> Result<(), JsValue> {
        target.unchecked_ref::<Self>().add_with_options(
            name,
            callback,
            &ListenerOptions::capture_passive(),
        )
    }
}

impl ListenerOptions {
    fn capture_passive() -> Self {
        let options = Self::new();
        options.set_capture(true);
        options.set_passive(true);
        options
    }
}
