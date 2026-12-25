use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::EventTarget;
use web_sys::js_sys::{Function, Object};

use super::{record, set_property};

// Bind the DOM operations needed here without enabling additional web-sys features.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = EventTarget, js_name = AbortSignal)]
    #[derive(Clone)]
    pub(crate) type InputAbortSignal;

    #[wasm_bindgen(method, structural, getter)]
    pub(super) fn aborted(this: &InputAbortSignal) -> bool;

    #[wasm_bindgen(js_name = AbortController)]
    pub(super) type AbortController;

    #[wasm_bindgen(method, structural, getter)]
    pub(super) fn signal(this: &AbortController) -> InputAbortSignal;

    #[wasm_bindgen(method, structural, catch)]
    pub(super) fn abort(this: &AbortController) -> Result<(), JsValue>;

    #[wasm_bindgen(extends = EventTarget, js_name = EventTarget)]
    type NativeTarget;

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn add(
        this: &NativeTarget,
        name: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = removeEventListener)]
    fn remove(
        this: &NativeTarget,
        name: &str,
        callback: &Function,
        capture: bool,
    ) -> Result<(), JsValue>;
}

pub(super) fn listen_native(
    target: &EventTarget,
    event_type: &str,
    callback: &Function,
    options: &Object,
) -> Result<(), JsValue> {
    target
        .unchecked_ref::<NativeTarget>()
        .add(event_type, callback, options)
}

pub(super) fn unlisten_native(
    target: &EventTarget,
    event_type: &str,
    callback: &Function,
    is_capture: bool,
) -> Result<(), JsValue> {
    target
        .unchecked_ref::<NativeTarget>()
        .remove(event_type, callback, is_capture)
}

pub(super) fn options(
    is_capture: bool,
    is_passive: bool,
    signal: Option<&InputAbortSignal>,
) -> Object {
    let options = record([
        ("capture", &is_capture.into()),
        ("passive", &is_passive.into()),
    ]);
    if let Some(signal) = signal {
        set_property(options.as_ref(), "signal", signal.as_ref());
    }
    options
}
