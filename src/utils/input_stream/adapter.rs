use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Object;
use web_sys::{Event, EventTarget};

use super::super::node_type::as_document;
use super::native::{listen_native, options, unlisten_native};
use super::{
    InputAbortSignal, InputClaim, InputSubscription, InputSubscriptionOptions, property,
    report_input_error, set_property, subscribe_input,
};

#[derive(Clone, Copy, Default)]
pub(crate) struct InputListenerOptions<'a> {
    pub(crate) is_capture: bool,
    pub(crate) is_passive: bool,
    pub(crate) is_once: bool,
    pub(crate) signal: Option<&'a InputAbortSignal>,
}

/// Window capture listeners join the stream. Document listeners lease a passive
/// window channel for history, but their callbacks stay in the native document
/// phase. Window bubble and element listeners remain native.
///
/// The callback receives the original event, including its native `currentTarget`.
/// A once or aborted listener releases all its registrations before returning.
pub(crate) fn listen_input(
    target: &EventTarget,
    event_type: &str,
    listener: impl Fn(Event) -> Result<(), JsValue> + 'static,
    config: InputListenerOptions<'_>,
) -> Result<InputSubscription, JsValue> {
    if config.signal.is_some_and(InputAbortSignal::aborted) {
        return Ok(InputSubscription(None));
    }

    let is_window = Object::is(&property(target.as_ref(), "window"), target.as_ref());
    let is_window_capture = is_window && config.is_capture;
    let is_window_focus = is_window && !config.is_capture && matches!(event_type, "blur" | "focus");
    let scope = Rc::new(RefCell::new(Some(Vec::new())));
    let weak_scope = Rc::downgrade(&scope);
    let is_once = config.is_once;
    let callback = move |event: Event| {
        let Some(scope) = weak_scope.upgrade() else {
            return Ok(());
        };
        if scope.borrow().is_none() {
            return Ok(());
        }
        if is_window_focus && event.target() != event.current_target() {
            return Ok(());
        }
        if is_once {
            let registrations = scope.borrow_mut().take();
            drop(registrations);
        }
        listener(event)
    };

    let registration = if is_window_capture {
        subscribe_input(
            target.unchecked_ref(),
            event_type,
            move |event| callback(event).map(|()| InputClaim::Continue),
            InputSubscriptionOptions {
                can_cancel: !config.is_passive,
                ..InputSubscriptionOptions::default()
            },
        )?
    } else {
        let history = as_document(target)
            .and_then(|document| document.default_view())
            .map(|view| {
                subscribe_input(
                    &view,
                    event_type,
                    |_| Ok(InputClaim::Continue),
                    InputSubscriptionOptions::default(),
                )
            })
            .transpose()?;
        let native = register_native(
            target,
            event_type,
            callback,
            config.is_capture,
            &options(config.is_capture, config.is_passive, config.signal),
        )?;
        InputSubscription::new(move || {
            drop(native);
            drop(history);
        })
    };

    let abort = config
        .signal
        .map(|signal| {
            let weak_scope = Rc::downgrade(&scope);
            let abort_options = options(false, false, None);
            set_property(abort_options.as_ref(), "once", &JsValue::TRUE);
            register_native(
                signal,
                "abort",
                move |_| {
                    if let Some(scope) = weak_scope.upgrade() {
                        let registrations = scope.borrow_mut().take();
                        drop(registrations);
                    }
                    Ok(())
                },
                false,
                &abort_options,
            )
        })
        .transpose()?;

    // If abort happened while registering, do not keep the stream lease alive.
    if config.signal.is_some_and(InputAbortSignal::aborted) {
        return Ok(InputSubscription(None));
    }
    if let Some(registrations) = scope.borrow_mut().as_mut() {
        registrations.push(registration);
        registrations.extend(abort);
    }
    Ok(InputSubscription::new(move || {
        let registrations = scope.borrow_mut().take();
        drop(registrations);
    }))
}

fn register_native(
    target: &EventTarget,
    event_type: &str,
    callback: impl Fn(Event) -> Result<(), JsValue> + 'static,
    is_capture: bool,
    options: &Object,
) -> Result<InputSubscription, JsValue> {
    let callback: Closure<dyn Fn(Event)> = Closure::own_aborting(move |event| {
        if let Err(error) = callback(event) {
            report_input_error(error);
        }
    });
    listen_native(
        target,
        event_type,
        callback.as_ref().unchecked_ref(),
        options,
    )?;
    let target = target.clone();
    let event_type = event_type.to_owned();
    Ok(InputSubscription::new(move || {
        if let Err(error) = unlisten_native(
            &target,
            &event_type,
            callback.as_ref().unchecked_ref(),
            is_capture,
        ) {
            report_input_error(error);
        }
    }))
}
