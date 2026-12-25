#[cfg(not(target_arch = "wasm32"))]
use std::{sync::OnceLock, time::Instant};

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Object, Reflect};
#[cfg(target_arch = "wasm32")]
use web_sys::{Element, KeyboardEvent as NativeKeyboardEvent, Window};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type ScrollableOption;
    #[wasm_bindgen(method, structural, catch, js_name = scrollIntoView)]
    fn scroll_nearest(this: &ScrollableOption, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(extends = Window, js_name = Window)]
    type ClockWindow;
    #[wasm_bindgen(method, structural, getter)]
    fn performance(this: &ClockWindow) -> Performance;

    type Performance;
    #[wasm_bindgen(method, structural)]
    fn now(this: &Performance) -> f64;
}

pub(super) fn is_rtl(event: &KeyboardEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<NativeKeyboardEvent>()
            .and_then(|event| event.target())
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| {
                target
                    .owner_document()?
                    .default_view()?
                    .get_computed_style(&target)
                    .ok()?
            })
            .and_then(|style| style.get_property_value("direction").ok())
            .is_some_and(|direction| direction == "rtl")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = event;
        false
    }
}

pub(super) fn scroll_to_option(id: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(option) = web_sys::window()
        .and_then(|view| view.document())
        .and_then(|document| document.get_element_by_id(id))
    {
        let options = Object::new();
        for key in ["block", "inline"] {
            let _ = Reflect::set(&options, &key.into(), &"nearest".into());
        }
        let _ = option
            .unchecked_ref::<ScrollableOption>()
            .scroll_nearest(&options);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

pub(super) fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().map_or(0.0, |view| {
            view.unchecked_ref::<ClockWindow>().performance().now()
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
    }
}
