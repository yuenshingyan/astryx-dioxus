//! Keyboard reports from Astryx `keyboard/keyboardHeight.ts`.
//! See `THIRD_PARTY_NOTICES.md`. A window's readers share one viewport measurement.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect, Set, WeakMap};
use web_sys::{Element, Event, EventTarget, Window};

use crate::utils::input_stream::{
    InputClaim, InputSubscription, InputSubscriptionOptions, subscribe_input,
};
use crate::utils::layout_viewport::{call, layout_viewport_height, number, property};
use crate::utils::node_type::{is_html_element, is_node};
use crate::utils::shared_realm::{realm_value, shared_key};

pub(crate) const KEYBOARD_EPSILON: f64 = 1.0;

#[derive(Clone)]
pub(crate) enum KeyboardHeightEvent {
    Viewport {
        height: f64,
        time: f64,
    },
    Focus {
        is_entering: bool,
        height: f64,
        time: f64,
        target: Option<EventTarget>,
        related_target: Option<EventTarget>,
    },
}

// Only native values cross copies. The active measurement's Rust resources stay
// in its originating instance, behind the record's callable detach function.
thread_local! {
    static STORES: WeakMap<Window, Object> = realm_value(
        &shared_key("keyboard/keyboard-height/stores", 1),
        WeakMap::new_typed,
        |value| value.dyn_into().ok(),
    );
}

struct Measurement {
    view: Window,
    record: Object,
    viewport_stops: Vec<ViewportListener>,
    resize_stop: Option<InputSubscription>,
    step_timer: Option<KeyboardTask>,
    step_height: f64,
    step_limit: f64,
}

pub(crate) fn is_keyboard_measurable(view: &Window) -> bool {
    let viewport = property(view.as_ref(), "visualViewport");
    !viewport.is_null()
        && !viewport.is_undefined()
        && view.top().ok().flatten().as_ref() == Some(view)
}

pub(crate) fn measure_keyboard_height(view: &Window) -> Result<f64, JsValue> {
    if !is_keyboard_measurable(view) {
        return Ok(0.0);
    }
    let viewport = property(view.as_ref(), "visualViewport");
    let height = layout_viewport_height(view)?
        - number(&viewport, "height")? * number(&viewport, "scale").unwrap_or(1.0);
    Ok(if height > KEYBOARD_EPSILON {
        (height * 100.0).round() / 100.0
    } else {
        0.0
    })
}

pub(crate) fn has_virtual_keyboard(view: &Window) -> bool {
    let navigator = property(view.as_ref(), "navigator");
    Reflect::has(&navigator, &"virtualKeyboard".into()).unwrap_or(false)
}

pub(crate) fn is_text_entry_control(element: Option<&Element>) -> bool {
    let Some(element) = element.filter(|element| is_html_element(element.as_ref())) else {
        return false;
    };
    if element.get_attribute("inputmode").as_deref() == Some("none") {
        return false;
    }
    match element.local_name().as_str() {
        "textarea" | "input" => {
            if property(element.as_ref(), "disabled").as_bool() == Some(true)
                || property(element.as_ref(), "readOnly").as_bool() == Some(true)
            {
                return false;
            }
            element.local_name() == "textarea"
                || !matches!(
                    element
                        .get_attribute("type")
                        .unwrap_or_else(|| "text".to_owned())
                        .to_ascii_lowercase()
                        .as_str(),
                    "button"
                        | "checkbox"
                        | "color"
                        | "file"
                        | "hidden"
                        | "image"
                        | "radio"
                        | "range"
                        | "reset"
                        | "submit"
                )
        }
        _ => element
            .matches("[contenteditable]:not([contenteditable=\"false\"])")
            .unwrap_or(false),
    }
}

fn set(record: &Object, name: &str, value: &JsValue) {
    let _ = Reflect::set(record, &name.into(), value);
}

fn listeners(record: &Object, has_focus: bool) -> Set {
    property(
        record.as_ref(),
        if has_focus {
            "focusListeners"
        } else {
            "listeners"
        },
    )
    .unchecked_into()
}

fn store_of(view: &Window) -> Object {
    STORES.with(|stores| {
        stores.get_checked(view).unwrap_or_else(|| {
            let record = Object::new();
            set(&record, "height", &0.0.into());
            set(&record, "listeners", Set::new(&JsValue::UNDEFINED).as_ref());
            set(
                &record,
                "focusListeners",
                Set::new(&JsValue::UNDEFINED).as_ref(),
            );
            set(&record, "detach", &JsValue::NULL);
            set(&record, "detachFocus", &JsValue::NULL);
            stores.set(view, &record);
            record
        })
    })
}

pub(crate) fn get_keyboard_height(view: &Window) -> Result<f64, JsValue> {
    let record = STORES.with(|stores| stores.get_checked(view));
    if let Some(record) = record
        && property(record.as_ref(), "detach").is_function()
    {
        return number(record.as_ref(), "height");
    }
    measure_keyboard_height(view)
}

/// Dropping the last subscription detaches viewport, window and focus listeners,
/// including when the last subscriber belongs to another compatible WASM copy.
pub(crate) struct KeyboardHeightSubscription {
    view: Window,
    record: Object,
    callback: Closure<dyn Fn(JsValue)>,
    has_focus: bool,
}

impl Drop for KeyboardHeightSubscription {
    fn drop(&mut self) {
        listeners(&self.record, false).delete(self.callback.as_ref());
        if self.has_focus {
            let focus_listeners = listeners(&self.record, true);
            focus_listeners.delete(self.callback.as_ref());
            if focus_listeners.size() == 0 {
                detach(&self.view, &self.record, "detachFocus");
            }
        }
        if listeners(&self.record, false).size() == 0 {
            detach(&self.view, &self.record, "detach");
        }
    }
}

fn detach(view: &Window, record: &Object, name: &str) {
    let stop = property(record.as_ref(), name);
    // Clear before calling the owner; cleanup is safe even during delivery.
    set(record, name, &JsValue::NULL);
    if let Ok(stop) = stop.dyn_into::<Function>() {
        report_keyboard_error(view, stop.call0(&JsValue::UNDEFINED).map(|_| ()));
    }
}

pub(crate) fn subscribe_keyboard_height(
    view: &Window,
    has_focus: bool,
    listener: impl Fn(KeyboardHeightEvent) + 'static,
) -> Result<KeyboardHeightSubscription, JsValue> {
    let record = store_of(view);
    let callback = Closure::<dyn Fn(JsValue)>::own_aborting(move |report| {
        if let Some(event) = event_from_value(&report) {
            listener(event);
        }
    });
    listeners(&record, false).add(callback.as_ref());
    if has_focus {
        listeners(&record, true).add(callback.as_ref());
    }
    // The guard also rolls back a partially attached subscription on failure.
    let subscription = KeyboardHeightSubscription {
        view: view.clone(),
        record: record.clone(),
        callback,
        has_focus,
    };
    if !property(record.as_ref(), "detach").is_function() {
        set(&record, "detach", &attach(view, &record)?);
    }
    if has_focus && !property(record.as_ref(), "detachFocus").is_function() {
        set(&record, "detachFocus", &attach_focus(view, &record)?);
    }
    Ok(subscription)
}

fn event_value(event: KeyboardHeightEvent) -> Object {
    let record = Object::new();
    let (height, time, name) = match event {
        KeyboardHeightEvent::Viewport { height, time } => (height, time, "viewport"),
        KeyboardHeightEvent::Focus {
            is_entering,
            height,
            time,
            target,
            related_target,
        } => {
            set(
                &record,
                "target",
                target.as_ref().map_or(&JsValue::NULL, AsRef::as_ref),
            );
            set(
                &record,
                "relatedTarget",
                related_target
                    .as_ref()
                    .map_or(&JsValue::NULL, AsRef::as_ref),
            );
            (
                height,
                time,
                if is_entering { "focusin" } else { "focusout" },
            )
        }
    };
    set(&record, "type", &name.into());
    set(&record, "height", &height.into());
    set(&record, "timeStamp", &time.into());
    record
}

fn event_target(value: JsValue) -> Option<EventTarget> {
    // Reports carry browser-owned targets, including targets from another
    // window whose EventTarget constructor differs from this copy's realm.
    value.is_object().then(|| value.unchecked_into())
}

fn event_from_value(value: &JsValue) -> Option<KeyboardHeightEvent> {
    let height = number(value, "height").ok()?;
    let time = number(value, "timeStamp").ok()?;
    match property(value, "type").as_string()?.as_str() {
        "viewport" => Some(KeyboardHeightEvent::Viewport { height, time }),
        name @ ("focusin" | "focusout") => Some(KeyboardHeightEvent::Focus {
            is_entering: name == "focusin",
            height,
            time,
            target: event_target(property(value, "target")),
            related_target: event_target(property(value, "relatedTarget")),
        }),
        _ => None,
    }
}

fn publish(view: &Window, record: &Object, event: KeyboardHeightEvent) {
    let is_focus = matches!(event, KeyboardHeightEvent::Focus { .. });
    let listeners = listeners(record, is_focus);
    let report = event_value(event);
    let snapshot = Array::from(listeners.as_ref());
    for callback in snapshot.iter() {
        // A callback removed by an earlier delivery must not be called, even if
        // that subscriber has already dropped its Rust closure in another copy.
        if listeners.has(&callback)
            && let Ok(callback) = callback.dyn_into::<Function>()
        {
            report_keyboard_error(
                view,
                callback.call1(&JsValue::UNDEFINED, &report).map(|_| ()),
            );
        }
    }
}

fn deliver(state: &Rc<RefCell<Measurement>>, height: f64, time: f64) {
    let (view, record) = {
        let state = state.borrow();
        (state.view.clone(), state.record.clone())
    };
    set(&record, "height", &height.into());
    publish(
        &view,
        &record,
        KeyboardHeightEvent::Viewport { height, time },
    );
}

fn on_viewport(state: &Rc<RefCell<Measurement>>, time: f64) -> Result<(), JsValue> {
    let view = state.borrow().view.clone();
    let height = measure_keyboard_height(&view)?;
    let shown = number(state.borrow().record.as_ref(), "height")?;
    let is_reduced = view
        .match_media("(prefers-reduced-motion: reduce)")?
        .is_some_and(|query| query.matches());
    if height > KEYBOARD_EPSILON
        && height < shown - KEYBOARD_EPSILON
        && has_virtual_keyboard(&view)
        && is_reduced
    {
        let now = keyboard_now(&view)?;
        {
            let mut state = state.borrow_mut();
            if state.step_timer.is_some() && (height - state.step_height).abs() < KEYBOARD_EPSILON {
                return Ok(());
            }
            if state.step_timer.is_none() {
                state.step_limit = now + 1000.0;
            }
            state.step_timer = None;
            state.step_height = height;
        }
        let weak = Rc::downgrade(state);
        let delay = 300.0_f64.min(state.borrow().step_limit - now);
        let task = KeyboardTask::timeout(&view, delay, move || {
            if let Some(state) = weak.upgrade() {
                state.borrow_mut().step_timer = None;
                let view = state.borrow().view.clone();
                let result = measure_keyboard_height(&view).and_then(|height| {
                    deliver(&state, height, keyboard_now(&view)?);
                    Ok(())
                });
                report_keyboard_error(&view, result);
            }
        })?;
        state.borrow_mut().step_timer = Some(task);
        return Ok(());
    }
    state.borrow_mut().step_timer = None;
    deliver(state, height, time);
    Ok(())
}

fn attach(view: &Window, record: &Object) -> Result<JsValue, JsValue> {
    set(record, "height", &measure_keyboard_height(view)?.into());
    let state = Rc::new(RefCell::new(Measurement {
        view: view.clone(),
        record: record.clone(),
        viewport_stops: Vec::new(),
        resize_stop: None,
        step_timer: None,
        step_height: 0.0,
        step_limit: 0.0,
    }));
    if let Some(viewport) = event_target(property(view.as_ref(), "visualViewport")) {
        for name in ["resize", "scroll"] {
            let weak = Rc::downgrade(&state);
            let view = view.clone();
            let stop = ViewportListener::new(&viewport, name, move |event| {
                if let Some(state) = weak.upgrade() {
                    report_keyboard_error(&view, on_viewport(&state, event.time_stamp()));
                }
            })?;
            state.borrow_mut().viewport_stops.push(stop);
        }
    }
    let weak = Rc::downgrade(&state);
    let resize_stop = subscribe_input(
        view,
        "resize",
        move |event| {
            if !event
                .target()
                .is_some_and(|target| is_node(target.as_ref()))
                && let Some(state) = weak.upgrade()
            {
                on_viewport(&state, event.time_stamp())?;
            }
            Ok(InputClaim::Continue)
        },
        InputSubscriptionOptions::default(),
    )?;
    state.borrow_mut().resize_stop = Some(resize_stop);
    let mut state = Some(state);
    let stop = Closure::<dyn FnMut()>::own_aborting(move || {
        if let Some(state) = state.take() {
            // An in-flight dispatch may still own the state. Detach resources
            // now rather than waiting for that dispatch's Rc to be released.
            let mut state = state.borrow_mut();
            state.viewport_stops.clear();
            state.resize_stop = None;
            state.step_timer = None;
        }
    });
    Ok(stop.into_js_value())
}

fn attach_focus(view: &Window, record: &Object) -> Result<JsValue, JsValue> {
    let mut stops = Vec::new();
    for (name, is_entering) in [("focusin", true), ("focusout", false)] {
        let record = record.clone();
        let report_view = view.clone();
        stops.push(subscribe_input(
            view,
            name,
            move |event| {
                let height = number(record.as_ref(), "height")?;
                let related_target = event_target(property(event.as_ref(), "relatedTarget"));
                publish(
                    &report_view,
                    &record,
                    KeyboardHeightEvent::Focus {
                        is_entering,
                        height,
                        time: event.time_stamp(),
                        target: event.target(),
                        related_target,
                    },
                );
                Ok(InputClaim::Continue)
            },
            InputSubscriptionOptions::default(),
        )?);
    }
    let stop = Closure::<dyn FnMut()>::own_aborting(move || stops.clear());
    Ok(stop.into_js_value())
}

struct ViewportListener {
    target: EventTarget,
    name: String,
    callback: Closure<dyn Fn(Event)>,
}

impl ViewportListener {
    fn new(
        target: &EventTarget,
        name: &str,
        callback: impl Fn(Event) + 'static,
    ) -> Result<Self, JsValue> {
        let callback = Closure::own_aborting(callback);
        target.add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())?;
        Ok(Self {
            target: target.clone(),
            name: name.to_owned(),
            callback,
        })
    }
}

impl Drop for ViewportListener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(
            &self.name,
            self.callback.as_ref().unchecked_ref(),
        );
    }
}

/// Cancellable native tasks keep Rust callbacks alive without leaking them to JS.
pub(crate) struct KeyboardTask {
    view: Window,
    id: i32,
    is_frame: bool,
    _callback: Closure<dyn FnMut()>,
}

impl KeyboardTask {
    pub(crate) fn timeout(
        view: &Window,
        delay: f64,
        callback: impl FnOnce() + 'static,
    ) -> Result<Self, JsValue> {
        Self::schedule(view, Some(delay), callback)
    }

    pub(crate) fn frame(view: &Window, callback: impl FnOnce() + 'static) -> Result<Self, JsValue> {
        Self::schedule(view, None, callback)
    }

    fn schedule(
        view: &Window,
        delay: Option<f64>,
        callback: impl FnOnce() + 'static,
    ) -> Result<Self, JsValue> {
        let mut callback = Some(callback);
        let callback: Closure<dyn FnMut()> = Closure::own_aborting(move || {
            if let Some(callback) = callback.take() {
                callback();
            }
        });
        let id = if let Some(delay) = delay {
            view.set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay.max(0.0).ceil().min(f64::from(i32::MAX)) as i32,
            )?
        } else {
            view.request_animation_frame(callback.as_ref().unchecked_ref())?
        };
        Ok(Self {
            view: view.clone(),
            id,
            is_frame: delay.is_none(),
            _callback: callback,
        })
    }
}

impl Drop for KeyboardTask {
    fn drop(&mut self) {
        if self.is_frame {
            let _ = self.view.cancel_animation_frame(self.id);
        } else {
            self.view.clear_timeout_with_handle(self.id);
        }
    }
}

pub(crate) fn keyboard_now(view: &Window) -> Result<f64, JsValue> {
    call(&property(view.as_ref(), "performance"), "now")?
        .as_f64()
        .filter(|time| time.is_finite())
        .ok_or_else(|| JsValue::from_str("Window performance clock is unavailable"))
}

pub(crate) fn report_keyboard_error(view: &Window, result: Result<(), JsValue>) {
    if let Err(error) = result {
        if let Ok(report) = property(view.as_ref(), "reportError").dyn_into::<Function>() {
            let _ = report.call1(view.as_ref(), &error);
        } else {
            let callback = Closure::once_into_js(move || Err::<(), _>(error));
            if let Ok(queue) = property(view.as_ref(), "queueMicrotask").dyn_into::<Function>() {
                let _ = queue.call1(view.as_ref(), &callback);
            }
        }
    }
}
