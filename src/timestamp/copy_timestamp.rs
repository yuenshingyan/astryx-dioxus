use std::cell::Cell;

use dioxus::prelude::{dioxus_core::Task, *};
use wasm_bindgen::{JsCast, JsValue, closure::ScopedClosure};
use web_sys::js_sys::futures::{JsFuture, future_to_promise};
use web_sys::js_sys::{Function, Promise, Reflect};
use web_sys::{Event, Window, window};

use super::browser_timeout::BrowserTimeout;
use super::timestamp_hover_card::CopyFeedback;

const RESET_AFTER_MS: i32 = 1500;

pub(super) fn use_copy_feedback(value: String) -> (CopyFeedback, EventHandler<MouseEvent>) {
    let mut feedback = use_signal(CopyFeedback::default);
    let mut task = use_signal(|| None::<Task>);
    let mut revision = use_signal(|| 0_u32);
    use_drop(move || {
        if let Some(task) = *task.peek() {
            task.cancel();
        }
    });
    let onclick = use_callback(move |_: MouseEvent| {
        let previous = task.take();
        if let Some(previous) = previous {
            previous.cancel();
        }
        let request = revision.peek().wrapping_add(1);
        revision.set(request);
        let Some(window) = window() else {
            return;
        };
        // Start synchronously in the click handler to preserve user activation.
        let write = Write::start(&window, &value);
        task.set(Some(spawn(async move {
            let is_written = write.finish().await;
            if *revision.peek() != request {
                return;
            }
            feedback.set(if is_written {
                CopyFeedback::Copied
            } else {
                CopyFeedback::Failed
            });
            if let Some(timer) = BrowserTimeout::new(&window, RESET_AFTER_MS) {
                timer.wait().await;
            }
            if *revision.peek() == request {
                task.set(None);
                feedback.set(CopyFeedback::Idle);
            }
        })));
    });
    (feedback(), onclick)
}

enum Write {
    Completed(bool),
    Pending(JsFuture),
}

impl Write {
    fn start(window: &Window, text: &str) -> Self {
        let text = JsValue::from_str(text);
        let Ok(result) = write_text(window, &text) else {
            return Self::Completed(legacy_copy(window, &text));
        };
        let result = JsFuture::from(Promise::resolve(&result));
        let window = window.clone();
        // Cancelling a click stops feedback and its timer, not the browser write
        // already in flight. Its legacy fallback still runs on any rejection.
        let settled = future_to_promise(async move {
            let is_written = result.await.is_ok() || legacy_copy(&window, &text);
            Ok(JsValue::from_bool(is_written))
        });
        Self::Pending(JsFuture::from(settled))
    }

    async fn finish(self) -> bool {
        match self {
            Self::Completed(is_written) => is_written,
            Self::Pending(result) => {
                result.await.ok().and_then(|value| value.as_bool()) == Some(true)
            }
        }
    }
}

fn write_text(window: &Window, text: &JsValue) -> Result<JsValue, JsValue> {
    let navigator = property(window.as_ref(), "navigator")?;
    let clipboard = property(&navigator, "clipboard")?;
    method(&clipboard, "writeText")?.call1(&clipboard, text)
}

fn legacy_copy(window: &Window, text: &JsValue) -> bool {
    let Some(document) = window.document() else {
        return false;
    };
    let Ok(command) = method(document.as_ref(), "execCommand") else {
        return false;
    };
    let did_write = Cell::new(false);
    let supply_text = |event: Event| {
        if supply_copy_text(&event, text).is_ok() {
            did_write.set(true);
        }
    };
    let callback = ScopedClosure::<dyn Fn(Event)>::borrow_aborting(&supply_text);
    let handler = callback.as_ref().unchecked_ref();
    if window
        .add_event_listener_with_callback_and_bool("copy", handler, true)
        .is_err()
    {
        return false;
    }
    let result = command.call1(document.as_ref(), &JsValue::from_str("copy"));
    let removal = window.remove_event_listener_with_callback_and_bool("copy", handler, true);
    removal.is_ok()
        && result.ok().and_then(|value| value.as_bool()) == Some(true)
        && did_write.get()
}

fn supply_copy_text(event: &Event, text: &JsValue) -> Result<(), JsValue> {
    let data = property(event.as_ref(), "clipboardData")?;
    method(&data, "setData")?.call2(&data, &JsValue::from_str("text/plain"), text)?;
    // Do not change focus or selection, or stop the event reaching other listeners.
    event.prevent_default();
    Ok(())
}

fn property(object: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &JsValue::from_str(key))
}

fn method(object: &JsValue, key: &str) -> Result<Function, JsValue> {
    property(object, key)?.dyn_into()
}
