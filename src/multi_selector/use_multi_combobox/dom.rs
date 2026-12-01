#[cfg(not(target_arch = "wasm32"))]
use std::{sync::OnceLock, time::Instant};

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::KeyboardEvent as NativeKeyboardEvent;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/multi_selector/use_multi_combobox/dom.js")]
extern "C" {
    #[wasm_bindgen(js_name = isComboboxRtl)]
    fn is_combobox_rtl(event: &NativeKeyboardEvent) -> bool;
    #[wasm_bindgen(js_name = scrollComboboxOption)]
    fn scroll_combobox_option(id: &str);
    #[wasm_bindgen(js_name = comboboxNow)]
    fn combobox_now() -> f64;
}

pub(super) fn is_rtl(event: &KeyboardEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<NativeKeyboardEvent>()
            .is_some_and(is_combobox_rtl)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = event;
        false
    }
}

pub(super) fn scroll_to_option(id: &str) {
    #[cfg(target_arch = "wasm32")]
    scroll_combobox_option(id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

pub(super) fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        combobox_now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
    }
}
