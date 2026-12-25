use std::cell::{Cell, RefCell};
use std::future::Future;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::futures::JsFuture;
use web_sys::js_sys::{Function, Promise, Reflect};
use web_sys::{Document, Element as DomElement, Event, Window, window};

use crate::AnnouncePoliteness;
use crate::hooks::use_announce::Announcer;

const RESET_AFTER_MS: i32 = 2000;

pub(super) fn use_copy_code(
    button_id: String,
    source: String,
    message: String,
) -> (bool, EventHandler<MouseEvent>) {
    let copied = use_signal(|| false);
    let feedback = use_hook(move || Feedback::new(copied));
    let cleanup = Rc::clone(&feedback);
    use_drop(move || cleanup.cancel());
    let handler = use_callback(move |_: MouseEvent| {
        let Some(view) = window() else { return };
        let write = start_copy(&view, &source);
        let feedback = Rc::clone(&feedback);
        let button_id = button_id.clone();
        let message = message.clone();
        // Dioxus cancels the feedback continuation on unmount; a native write
        // already accepted by the browser is not a cancellable operation.
        spawn(async move {
            if write.await
                && let Some(button) = view
                    .document()
                    .and_then(|doc| doc.get_element_by_id(&button_id))
            {
                feedback.show(view, button, message);
            }
        });
    });
    (copied(), handler)
}

struct Feedback {
    copied: Signal<bool>,
    timer: RefCell<Option<ResetTimer>>,
    on_timeout: Closure<dyn Fn()>,
}

struct ResetTimer {
    view: Window,
    handle: i32,
    _announcer: Announcer,
}

impl Drop for ResetTimer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}

impl Feedback {
    fn new(copied: Signal<bool>) -> Rc<Self> {
        Rc::new_cyclic(|feedback: &Weak<Self>| {
            let weak = feedback.clone();
            Self {
                copied,
                timer: RefCell::new(None),
                on_timeout: Closure::own_aborting(move || {
                    if let Some(feedback) = weak.upgrade() {
                        feedback.cancel();
                        feedback.set_copied(false);
                    }
                }),
            }
        })
    }

    fn show(&self, view: Window, button: DomElement, message: String) {
        self.cancel();
        let announcer = Announcer::new();
        let anchor = button.clone();
        announcer.announce(&button, message, AnnouncePoliteness::Polite, move || {
            anchor.is_connected()
        });
        let Ok(handle) = view.set_timeout_with_callback_and_timeout_and_arguments_0(
            self.on_timeout.as_ref().unchecked_ref(),
            RESET_AFTER_MS,
        ) else {
            self.set_copied(false);
            return;
        };
        self.timer.replace(Some(ResetTimer {
            view,
            handle,
            _announcer: announcer,
        }));
        self.set_copied(true);
    }

    fn cancel(&self) {
        self.timer.take();
    }

    fn set_copied(&self, is_copied: bool) {
        let mut copied = self.copied;
        if *copied.peek() != is_copied {
            copied.set(is_copied);
        }
    }
}

fn start_copy(view: &Window, source: &str) -> impl Future<Output = bool> + use<> {
    let view = view.clone();
    let source = JsValue::from_str(source);
    // Invoke writeText or the synchronous fallback before yielding the click's
    // user activation. Only an actual NotAllowedError retries via a copy event.
    let attempt = match start_clipboard_write(&view, &source) {
        Ok(Some(write)) => ClipboardAttempt::Pending(write),
        Ok(None) => ClipboardAttempt::Complete(legacy_copy(&view, &source)),
        Err(error) if is_not_allowed(&error) => {
            ClipboardAttempt::Complete(legacy_copy(&view, &source))
        }
        Err(_) => ClipboardAttempt::Complete(false),
    };
    async move {
        match attempt {
            ClipboardAttempt::Complete(is_written) => is_written,
            ClipboardAttempt::Pending(write) => match write.await {
                Ok(_) => true,
                Err(error) if is_not_allowed(&error) => legacy_copy(&view, &source),
                Err(_) => false,
            },
        }
    }
}

enum ClipboardAttempt {
    Complete(bool),
    Pending(JsFuture),
}

fn start_clipboard_write(view: &Window, source: &JsValue) -> Result<Option<JsFuture>, JsValue> {
    let Some(document) = view.document() else {
        return Ok(None);
    };
    let navigator = property(view.as_ref(), "navigator")?;
    let clipboard = property(&navigator, "clipboard")?;
    if clipboard.is_null_or_undefined() || !allows_clipboard_write(&document)? {
        return Ok(None);
    }
    let write = method(&clipboard, "writeText")?.call1(&clipboard, source)?;
    Ok(Some(JsFuture::from(Promise::resolve(&write))))
}

fn allows_clipboard_write(document: &Document) -> Result<bool, JsValue> {
    let policy = property(document.as_ref(), "permissionsPolicy")?;
    let policy = if policy.is_null_or_undefined() {
        property(document.as_ref(), "featurePolicy")?
    } else {
        policy
    };
    if policy.is_null_or_undefined() {
        return Ok(true);
    }
    let allows = property(&policy, "allowsFeature")?;
    if allows.is_null_or_undefined() {
        return Ok(true);
    }
    let allows = allows.dyn_into::<Function>()?;
    Ok(allows.call1(&policy, &"clipboard-write".into())?.as_bool() != Some(false))
}

fn legacy_copy(view: &Window, source: &JsValue) -> bool {
    let Some(document) = view.document() else {
        return false;
    };
    if property(view.as_ref(), "navigator")
        .and_then(|navigator| property(&navigator, "userActivation"))
        .ok()
        .filter(|value| !value.is_null_or_undefined())
        .and_then(|activation| property(&activation, "isActive").ok())
        .and_then(|active| active.as_bool())
        == Some(false)
    {
        return false;
    }
    let Ok(command) = method(document.as_ref(), "execCommand") else {
        return false;
    };
    let did_write = Cell::new(false);
    let supply_text = |event: Event| {
        if supply_copy_text(&event, source).is_ok() {
            did_write.set(true);
        }
    };
    // execCommand dispatches copy synchronously. Supply stored text without
    // adding a temporary input, moving focus, or changing the selection.
    let callback = Closure::<dyn Fn(Event)>::borrow_aborting(&supply_text);
    let handler = callback.as_ref().unchecked_ref();
    if view
        .add_event_listener_with_callback_and_bool("copy", handler, true)
        .is_err()
    {
        return false;
    }
    let result = command.call1(document.as_ref(), &"copy".into());
    let _ = view.remove_event_listener_with_callback_and_bool("copy", handler, true);
    result.ok().and_then(|value| value.as_bool()) == Some(true) && did_write.get()
}

fn supply_copy_text(event: &Event, source: &JsValue) -> Result<(), JsValue> {
    let data = property(event.as_ref(), "clipboardData")?;
    method(&data, "setData")?.call2(&data, &"text/plain".into(), source)?;
    event.prevent_default();
    event.stop_immediate_propagation();
    Ok(())
}

fn is_not_allowed(error: &JsValue) -> bool {
    property(error, "name")
        .ok()
        .and_then(|name| name.as_string())
        .as_deref()
        == Some("NotAllowedError")
}

fn property(object: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &JsValue::from_str(key))
}

fn method(object: &JsValue, key: &str) -> Result<Function, JsValue> {
    property(object, key)?.dyn_into()
}
