use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlInputElement};

pub(super) fn restore_value(node: Signal<Option<MountedEvent>>, value: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(node) = node.peek().as_ref() {
        let data = node.data();
        if let Some(input) = data
            .downcast::<DomElement>()
            .and_then(|element| element.dyn_ref::<HtmlInputElement>())
            && input.value() != value
        {
            // Virtual DOM diffing cannot see edits refused without a prop change.
            input.set_value(value);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (node, value);
}
