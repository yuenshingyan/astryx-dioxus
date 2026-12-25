use dioxus::prelude::FormEvent;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsValue, throw_val};
#[cfg(target_arch = "wasm32")]
use web_sys::Event;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Reflect;

#[cfg(target_arch = "wasm32")]
fn has_partial_date(event: &Event) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let validity = Reflect::get(&target, &JsValue::from_str("validity"))
        .unwrap_or_else(|error| throw_val(error));
    !validity.is_null_or_undefined()
        && Reflect::get(&validity, &JsValue::from_str("badInput"))
            .unwrap_or_else(|error| throw_val(error))
            == JsValue::TRUE
}

// Native segmented controls use an empty value both for clear and for drafts
// with unfilled segments. Don't send a clear while the browser reports badInput.
pub(super) fn is_partial_entry(_event: &FormEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        _event
            .data()
            .downcast::<Event>()
            .is_some_and(has_partial_date)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}
