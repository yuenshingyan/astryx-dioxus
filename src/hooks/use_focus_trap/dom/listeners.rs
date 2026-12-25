use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Event, EventTarget, Window};

pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    is_capture: bool,
    callback: Closure<dyn Fn(Event)>,
}

impl Listener {
    pub(super) fn bind(
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        callback: impl Fn(Event) + 'static,
    ) -> Option<Self> {
        let callback: Closure<dyn Fn(Event)> = Closure::own_assert_unwind_safe(callback);
        target
            .add_event_listener_with_callback_and_bool(
                name,
                callback.as_js_value().unchecked_ref(),
                is_capture,
            )
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            is_capture,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
            self.is_capture,
        );
    }
}

pub(super) struct Timer {
    view: Window,
    id: i32,
    _callback: Closure<dyn Fn()>,
}

impl Timer {
    pub(super) fn start(view: Window, callback: impl Fn() + 'static) -> Option<Self> {
        let callback: Closure<dyn Fn()> = Closure::own_assert_unwind_safe(callback);
        let id = view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_js_value().unchecked_ref(),
                0,
            )
            .ok()?;
        Some(Self {
            view,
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
