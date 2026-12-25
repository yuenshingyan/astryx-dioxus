#[cfg(not(target_arch = "wasm32"))]
use std::future::{Ready, ready};

use super::component::CodeBlockCopyError;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn start_copy(_source: &str) -> Ready<Result<(), CodeBlockCopyError>> {
    ready(Err(CodeBlockCopyError::Unavailable))
}

#[cfg(target_arch = "wasm32")]
pub(super) use browser::start_copy;

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::future::Future;

    use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
    use web_sys::js_sys::{Promise, Reflect, futures::JsFuture};
    use web_sys::window;

    use super::CodeBlockCopyError;

    #[wasm_bindgen]
    extern "C" {
        type Navigator;
        type Clipboard;

        #[wasm_bindgen(method, getter, structural, catch)]
        fn clipboard(this: &Navigator) -> Result<Clipboard, JsValue>;

        #[wasm_bindgen(method, structural, catch, js_name = writeText)]
        fn write_text(this: &Clipboard, text: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = String)]
        fn string_from_value(value: &JsValue) -> Result<String, JsValue>;
    }

    pub(in super::super) fn start_copy(
        source: &str,
    ) -> impl Future<Output = Result<(), CodeBlockCopyError>> + use<> {
        // Start the write inside the click handler, while the browser's user
        // activation is still available. Only its settlement is asynchronous.
        let write = window().map(|view| {
            let navigator = Reflect::get(view.as_ref(), &"navigator".into())?;
            let clipboard = navigator.unchecked_ref::<Navigator>().clipboard()?;
            let result = clipboard.write_text(source)?;
            Ok(JsFuture::from(Promise::resolve(&result)))
        });
        async move {
            let result = match write {
                None => return Err(CodeBlockCopyError::Unavailable),
                Some(Ok(pending)) => pending.await,
                Some(Err(error)) => Err(error),
            };
            result.map(|_| ()).map_err(|error| {
                string_from_value(&error).map_or(
                    CodeBlockCopyError::Unavailable,
                    CodeBlockCopyError::Rejected,
                )
            })
        }
    }
}
