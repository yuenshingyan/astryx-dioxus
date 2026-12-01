use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsValue, closure::ScopedClosure, prelude::wasm_bindgen};

use super::{NativeKeyEvent, UseTypeahead, UseTypeaheadOptions};

#[wasm_bindgen(module = "/src/utils/use_typeahead.js")]
extern "C" {
    type TypeaheadController;

    #[wasm_bindgen(js_name = createTypeahead)]
    fn create_typeahead(matcher_source: &str) -> TypeaheadController;

    #[wasm_bindgen(method)]
    fn reset(this: &TypeaheadController);

    #[wasm_bindgen(method, js_name = onKeyDown)]
    fn on_key_down(
        this: &TypeaheadController,
        event: &NativeKeyEvent,
        get_item_labels: &ScopedClosure<dyn Fn() -> JsValue>,
        on_match: &ScopedClosure<dyn Fn(usize)>,
        get_current_index: &ScopedClosure<dyn Fn() -> i32>,
        is_disabled: &ScopedClosure<dyn Fn(usize) -> bool>,
        reset_ms: u32,
    ) -> bool;
}

pub(super) fn use_controller(options: UseTypeaheadOptions) -> UseTypeahead {
    let controller = use_hook(|| Rc::new(create_typeahead(include_str!("../typeahead_match.js"))));
    let clear = {
        let controller = Rc::clone(&controller);
        use_callback(move |()| controller.reset())
    };
    let key_down = use_callback(move |event: NativeKeyEvent| {
        let get_item_labels = || {
            options
                .get_item_labels
                .call(())
                .into_iter()
                .map(|label| label.map_or(JsValue::NULL, JsValue::from))
                .collect::<Vec<_>>()
                .into()
        };
        let on_match = |index| options.on_match.call(index);
        let get_current_index = || {
            options
                .get_current_index
                .map_or(-1, |current| current.call(()))
        };
        let is_disabled = |index| {
            options
                .is_disabled
                .is_some_and(|disabled| disabled.call(index))
        };
        controller.on_key_down(
            &event,
            &ScopedClosure::<dyn Fn() -> JsValue>::borrow(&get_item_labels),
            &ScopedClosure::<dyn Fn(usize)>::borrow(&on_match),
            &ScopedClosure::<dyn Fn() -> i32>::borrow(&get_current_index),
            &ScopedClosure::<dyn Fn(usize) -> bool>::borrow(&is_disabled),
            options.reset_ms,
        )
    });
    UseTypeahead { clear, key_down }
}
