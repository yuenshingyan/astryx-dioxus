use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::rc::Rc;
use std::task::{Poll, Waker};

use wasm_bindgen::{JsCast, JsValue, closure::ScopedClosure, prelude::wasm_bindgen};
use web_sys::js_sys::futures::{JsFuture, future_to_promise};
use web_sys::js_sys::{Function, Promise, Reflect};
use web_sys::{Document, Event, Window, window};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = DOMException)]
    type DomException;
}

enum Write {
    Completed(bool),
    Pending(JsFuture),
}

pub(super) fn start_write(text: &str) -> impl Future<Output = bool> + use<> {
    let write = window().and_then(|window| begin_write(window, text).ok());
    async move {
        match write {
            Some(Write::Completed(is_written)) => is_written,
            Some(Write::Pending(result)) => {
                result.await.ok().and_then(|value| value.as_bool()) == Some(true)
            }
            None => false,
        }
    }
}

fn begin_write(window: Window, text: &str) -> Result<Write, JsValue> {
    let Some(document) = window.document() else {
        return Ok(Write::Completed(false));
    };
    let navigator = property(window.as_ref(), "navigator")?;
    let text = JsValue::from_str(text);
    if !is_write_allowed(&document)? {
        return Ok(Write::Completed(copy_command(
            &window, &document, &navigator, &text,
        )?));
    }
    let clipboard = property(&navigator, "clipboard")?;
    let Some(write_text) = method(&clipboard, "writeText")? else {
        return Ok(Write::Completed(copy_command(
            &window, &document, &navigator, &text,
        )?));
    };
    let result = match write_text.call1(&clipboard, &text) {
        Ok(result) => result,
        Err(error) if is_not_allowed(&error) => {
            return Ok(Write::Completed(copy_command(
                &window, &document, &navigator, &text,
            )?));
        }
        Err(error) => return Err(error),
    };
    let result = JsFuture::from(Promise::resolve(&result));
    // Settle the browser operation (including gesture-based fallback) as soon as
    // the promise settles, even if the caller delays polling the Rust future.
    let settled = future_to_promise(async move {
        let is_written = match result.await {
            Ok(_) => true,
            Err(error) if is_not_allowed(&error) => {
                copy_command(&window, &document, &navigator, &text).unwrap_or(false)
            }
            Err(_) => false,
        };
        Ok(JsValue::from_bool(is_written))
    });
    Ok(Write::Pending(JsFuture::from(settled)))
}

fn is_not_allowed(error: &JsValue) -> bool {
    error.is_instance_of::<DomException>()
        && property(error, "name")
            .ok()
            .and_then(|name| name.as_string())
            .as_deref()
            == Some("NotAllowedError")
}

fn is_write_allowed(document: &Document) -> Result<bool, JsValue> {
    let mut policy = property(document.as_ref(), "permissionsPolicy")?;
    if policy.is_null_or_undefined() {
        policy = property(document.as_ref(), "featurePolicy")?;
    }
    let Some(allows_feature) = method(&policy, "allowsFeature")? else {
        return Ok(true);
    };
    let allowed = allows_feature.call1(&policy, &JsValue::from_str("clipboard-write"))?;
    Ok(allowed.as_bool() != Some(false))
}

fn copy_command(
    window: &Window,
    document: &Document,
    navigator: &JsValue,
    text: &JsValue,
) -> Result<bool, JsValue> {
    let activation = property(navigator, "userActivation")?;
    if !activation.is_null_or_undefined()
        && property(&activation, "isActive")?.as_bool() == Some(false)
    {
        return Ok(false);
    }
    let Some(exec_command) = method(document.as_ref(), "execCommand")? else {
        return Ok(false);
    };
    let is_written = Cell::new(false);
    let write = |event: Event| {
        if supply_copy_text(&event, text).unwrap_or(false) {
            is_written.set(true);
        }
    };
    let callback = ScopedClosure::<dyn Fn(Event)>::borrow_aborting(&write);
    let handler = callback.as_ref().unchecked_ref();
    window.add_event_listener_with_callback_and_bool("copy", handler, true)?;
    let result = exec_command.call1(document.as_ref(), &JsValue::from_str("copy"));
    // Remove the exact capture listener even when the command threw.
    window.remove_event_listener_with_callback_and_bool("copy", handler, true)?;
    Ok(result?.as_bool() == Some(true) && is_written.get())
}

fn supply_copy_text(event: &Event, text: &JsValue) -> Result<bool, JsValue> {
    let transfer = property(event.as_ref(), "clipboardData")?;
    let Some(set_data) = method(&transfer, "setData")? else {
        return Ok(false);
    };
    // Inject into the copy event instead of selecting a hidden field; the
    // command then leaves focus and the user's selection alone.
    set_data.call2(&transfer, &JsValue::from_str("text/plain"), text)?;
    event.prevent_default();
    event.stop_immediate_propagation();
    Ok(true)
}

// Probe optional browser APIs without adding web-sys features or assuming they
// exist (clipboard access, in particular, depends on the document's context).
fn property(object: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &JsValue::from_str(key))
}

fn method(object: &JsValue, key: &str) -> Result<Option<Function>, JsValue> {
    if object.is_null_or_undefined() {
        return Ok(None);
    }
    let value = property(object, key)?;
    Ok(value.is_function().then(|| value.unchecked_into()))
}

enum TimerState {
    Waiting(Option<Waker>),
    Elapsed,
}

struct ResetTimer {
    window: Window,
    handle: i32,
    state: Rc<RefCell<TimerState>>,
    _callback: ScopedClosure<'static, dyn FnMut()>,
}

impl ResetTimer {
    fn new(delay_ms: u32) -> Option<Self> {
        let window = window()?;
        let state = Rc::new(RefCell::new(TimerState::Waiting(None)));
        let timer_state = Rc::clone(&state);
        let callback = ScopedClosure::<dyn FnMut()>::once_aborting(move || {
            if let TimerState::Waiting(Some(waker)) = timer_state.replace(TimerState::Elapsed) {
                waker.wake();
            }
        });
        let delay_ms = i32::try_from(delay_ms).unwrap_or(i32::MAX);
        let handle = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay_ms,
            )
            .ok()?;
        Some(Self {
            window,
            handle,
            state,
            _callback: callback,
        })
    }

    async fn wait(self) {
        poll_fn(|cx| match &mut *self.state.borrow_mut() {
            TimerState::Waiting(waker) => {
                *waker = Some(cx.waker().clone());
                Poll::Pending
            }
            TimerState::Elapsed => Poll::Ready(()),
        })
        .await;
    }
}

impl Drop for ResetTimer {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.handle);
    }
}

pub(super) fn start_reset_timer(delay_ms: u32) -> Option<impl Future<Output = ()>> {
    ResetTimer::new(delay_ms).map(ResetTimer::wait)
}
