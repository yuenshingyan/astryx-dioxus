use dioxus::prelude::FormEvent;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;
#[cfg(target_arch = "wasm32")]
use web_sys::Event;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
export function hasPartialDate(event) {
  return event.target?.validity?.badInput === true;
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = hasPartialDate)]
    fn has_partial_date(event: &Event) -> bool;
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
