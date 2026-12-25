use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::Window;

/// A host-owned timer; dropping its owner cancels the pending callback.
pub(super) struct Timer {
    view: Window,
    id: i32,
    _callback: Closure<dyn Fn()>,
}

impl Timer {
    pub(super) fn new(
        view: &Window,
        delay: i32,
        callback: impl Fn() + 'static,
    ) -> Result<Self, JsValue> {
        let callback: Closure<dyn Fn()> = Closure::own_assert_unwind_safe(callback);
        let id = view.set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_js_value().unchecked_ref(),
            delay,
        )?;
        Ok(Self {
            view: view.clone(),
            id,
            _callback: callback,
        })
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.id);
    }
}
