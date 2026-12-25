use dioxus::prelude::*;

pub(super) fn use_list_paste(
    pattern: String,
    on_values: EventHandler<Vec<String>>,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    return browser::use_list_paste(pattern, on_values);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (pattern, on_values);
        use_callback(|_: MountedEvent| {})
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
    use web_sys::js_sys::{Array, Function, JsString, Reflect, RegExp};
    use web_sys::{Element as DomElement, Event as DomEvent, HtmlInputElement};

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(extends = DomEvent, js_name = ClipboardEvent)]
        type ClipboardEvent;
        #[wasm_bindgen(method, getter, structural, js_name = clipboardData)]
        fn clipboard_data(this: &ClipboardEvent) -> Option<ClipboardData>;
        #[wasm_bindgen(js_name = DataTransfer)]
        type ClipboardData;
        #[wasm_bindgen(method, structural, js_name = getData)]
        fn get_data(this: &ClipboardData, format: &str) -> JsString;

        #[wasm_bindgen(extends = RegExp, js_name = RegExp)]
        type Separator;
        #[wasm_bindgen(method, structural, js_name = test)]
        fn test_text(this: &Separator, text: &JsString) -> bool;
    }

    struct PasteListener {
        target: DomElement,
        callback: Closure<dyn FnMut(DomEvent)>,
    }

    impl Drop for PasteListener {
        fn drop(&mut self) {
            let _ = self.target.remove_event_listener_with_callback(
                "paste",
                self.callback.as_ref().unchecked_ref(),
            );
        }
    }

    pub(super) fn use_list_paste(
        pattern: String,
        on_values: EventHandler<Vec<String>>,
    ) -> EventHandler<MountedEvent> {
        let slot = use_hook(|| Rc::new(RefCell::new(None::<PasteListener>)));
        let cleanup = slot.clone();
        use_drop(move || {
            cleanup.borrow_mut().take();
        });
        let publish = use_callback(move |values| on_values.call(values));
        use_callback(move |event: MountedEvent| {
            slot.borrow_mut().take();
            if let Some(target) = event.data().downcast::<DomElement>().cloned()
                && let Some(listener) = PasteListener::attach(target, &pattern, publish)
            {
                slot.replace(Some(listener));
            }
        })
    }

    impl PasteListener {
        fn attach(
            target: DomElement,
            pattern: &str,
            publish: EventHandler<Vec<String>>,
        ) -> Option<Self> {
            let view = target.owner_document()?.default_view()?;
            let constructor = Reflect::get(view.as_ref(), &JsValue::from_str("RegExp"))
                .ok()?
                .dyn_into::<Function>()
                .ok()?;
            // A malformed caller pattern must leave the browser's ordinary paste untouched.
            let separator = compile(&constructor, pattern)?;
            let capture_probe = compile(&constructor, &format!("(?:{pattern})|"))?;
            let stride = capture_probe.exec("")?.length().max(1) as usize;
            let callback = Closure::<dyn FnMut(DomEvent)>::own_aborting(move |event: DomEvent| {
                let input = event
                    .target()
                    .and_then(|node| node.dyn_into::<HtmlInputElement>().ok());
                if input.is_none_or(|input| input.disabled() || input.read_only()) {
                    return;
                }
                let Some(text) = event
                    .dyn_ref::<ClipboardEvent>()
                    .and_then(ClipboardEvent::clipboard_data)
                    .map(|data| data.get_data("text/plain"))
                else {
                    return;
                };
                if text.length() == 0 || !separator.unchecked_ref::<Separator>().test_text(&text) {
                    return;
                }
                // String.split interleaves the captures with actual list members.
                let values = text
                    .split_by_pattern(&separator)
                    .iter()
                    .step_by(stride)
                    .filter_map(|value| value.dyn_into::<JsString>().ok())
                    .map(|value| value.trim())
                    .filter(|value| value.length() > 0)
                    .map(String::from)
                    .collect::<Vec<_>>();
                if !values.is_empty() {
                    event.prevent_default();
                    publish.call(values);
                }
            });
            target
                .add_event_listener_with_callback("paste", callback.as_ref().unchecked_ref())
                .ok()?;
            Some(Self { target, callback })
        }
    }

    fn compile(constructor: &Function, source: &str) -> Option<RegExp> {
        let args = Array::new();
        args.push(&JsValue::from_str(source));
        Reflect::construct(constructor, &args)
            .ok()
            .map(|value| value.unchecked_into())
    }
}
