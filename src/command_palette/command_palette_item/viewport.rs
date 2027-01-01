use wasm_bindgen::{JsCast, throw_val};
use web_sys::Element;
use web_sys::js_sys::{Function, Object, Reflect};

pub(super) fn scroll_highlighted_item(element: &Element) {
    let method = Reflect::get(element.as_ref(), &"scrollIntoView".into())
        .unwrap_or_else(|error| throw_val(error));
    if method.is_null() || method.is_undefined() {
        return;
    }
    let scroll = method.dyn_into::<Function>().unwrap_or_else(|_| {
        throw_val(web_sys::js_sys::TypeError::new("scrollIntoView is not callable").into())
    });
    // Leave behavior and inline alignment to the browser, as in the standalone item.
    let options = Object::new();
    let _ = Reflect::set(&options, &"block".into(), &"nearest".into())
        .unwrap_or_else(|error| throw_val(error));
    let _ = scroll
        .call1(element.as_ref(), &options)
        .unwrap_or_else(|error| throw_val(error));
}
