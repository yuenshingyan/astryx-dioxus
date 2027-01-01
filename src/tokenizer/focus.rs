#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{Element, FocusOptions, window};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type FocusTarget;

    #[wasm_bindgen(method, structural, catch)]
    fn focus(this: &FocusTarget, options: &FocusOptions) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn blur(this: &FocusTarget) -> Result<(), JsValue>;
}

pub(super) fn focus_control(id: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(node) = window()
        .and_then(|view| view.document())
        .and_then(|document| document.get_element_by_id(id))
    {
        focus_without_scroll(&node);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

pub(super) fn blur_control(root_id: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(document) = window().and_then(|view| view.document())
        && let Some(root) = document.get_element_by_id(root_id)
        && let Some(active) = document.active_element()
        && root.contains(Some(active.unchecked_ref()))
    {
        let _ = active.unchecked_ref::<FocusTarget>().blur();
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = root_id;
}

#[cfg(target_arch = "wasm32")]
pub(super) fn focus_without_scroll(node: &Element) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = node.unchecked_ref::<FocusTarget>().focus(&options);
}
