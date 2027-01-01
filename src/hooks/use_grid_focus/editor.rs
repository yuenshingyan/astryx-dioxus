use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};

use super::navigation::caret_owns_key;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = HtmlElement, js_name = HTMLTextAreaElement)]
    type TextArea;

    #[wasm_bindgen(method, getter, structural, js_name = selectionStart)]
    fn selection_start(this: &TextArea) -> u32;

    #[wasm_bindgen(method, getter, structural, js_name = selectionEnd)]
    fn selection_end(this: &TextArea) -> u32;

    #[wasm_bindgen(method, getter, structural)]
    fn value(this: &TextArea) -> String;
}

pub(super) fn is_rtl(element: &Element) -> bool {
    element
        .owner_document()
        .and_then(|document| document.default_view())
        .and_then(|window| window.get_computed_style(element).ok().flatten())
        .and_then(|style| style.get_property_value("direction").ok())
        .is_some_and(|direction| direction == "rtl")
}

pub(super) fn defers_to_editor(active: &Element, event: &KeyboardEvent, key: &str) -> bool {
    if active.namespace_uri().as_deref() != Some("http://www.w3.org/1999/xhtml") {
        return false;
    }
    if active.unchecked_ref::<HtmlElement>().is_content_editable() {
        return true;
    }
    let (start, end, value) = match active.local_name().as_str() {
        "textarea" => {
            let editor: &TextArea = active.unchecked_ref();
            (
                Some(editor.selection_start()),
                Some(editor.selection_end()),
                editor.value(),
            )
        }
        "input" => {
            let editor: &HtmlInputElement = active.unchecked_ref();
            if !matches!(
                editor.type_().as_str(),
                "text" | "search" | "url" | "tel" | "email" | "password" | "number"
            ) {
                return false;
            }
            (
                editor.selection_start().ok().flatten(),
                editor.selection_end().ok().flatten(),
                editor.value(),
            )
        }
        _ => return false,
    };
    caret_owns_key(
        key,
        start,
        end,
        &value,
        event.shift_key(),
        matches!(key, "ArrowLeft" | "ArrowRight") && is_rtl(active),
    )
}
