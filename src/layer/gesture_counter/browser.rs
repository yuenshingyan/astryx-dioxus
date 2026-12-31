// Adapted from Astryx Layer/gestureCounter.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. See THIRD_PARTY_NOTICES.md.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, Object, Reflect, WeakMap, WeakSet};
use web_sys::{Document, Element, Event, Window};

use crate::utils::input_stream::{
    InputClaim, InputListenerOptions, InputSubscription, InputSubscriptionOptions, listen_input,
    subscribe_input,
};
use crate::utils::shared_realm::{realm_value, shared_key};
use crate::utils::touch_end_mark::{clear_touch_end_mark, is_touch_end_cancelled};

#[wasm_bindgen]
extern "C" {
    type CaptureElement;

    #[wasm_bindgen(method, structural, catch, js_name = setPointerCapture)]
    fn capture(this: &CaptureElement, pointer_id: i32) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = releasePointerCapture)]
    fn release_capture(this: &CaptureElement, pointer_id: i32) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = hasPointerCapture)]
    fn has_capture(this: &CaptureElement, pointer_id: i32) -> Result<bool, JsValue>;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &CaptureElement) -> JsValue;
}

struct State {
    object: Object,
    documents: WeakSet<Document>,
    listeners: WeakMap<Document, JsValue>,
}

impl State {
    fn new() -> Self {
        let object = Object::new();
        set(&object, "gesture", &0.into());
        for name in [
            "clickedGesture",
            "contextMenuGesture",
            "pressPointerId",
            "releasingGesture",
            "claimedPress",
            "unsubscribePress",
        ] {
            set(&object, name, &JsValue::NULL);
        }
        Self::from_object(object)
    }

    fn parse(value: JsValue) -> Option<Self> {
        property(&value, "gesture").as_f64()?;
        Some(Self::from_object(value.dyn_into().ok()?))
    }

    fn from_object(object: Object) -> Self {
        // Compatible older copies may not yet know about the release window.
        for (name, default) in [
            ("releasingGesture", JsValue::NULL),
            ("isDispatchingRelease", JsValue::FALSE),
            ("releasingPointerType", JsValue::from_str("")),
        ] {
            if property(&object, name).is_undefined() {
                set(&object, name, &default);
            }
        }
        let documents = property(&object, "listenedDocuments")
            .dyn_into::<WeakSet<Document>>()
            .unwrap_or_else(|_| {
                let documents = WeakSet::new_typed();
                set(&object, "listenedDocuments", documents.as_ref());
                documents
            });
        let listeners = property(&object, "documentListeners")
            .dyn_into::<WeakMap<Document, JsValue>>()
            .unwrap_or_else(|_| {
                let listeners = WeakMap::new_typed();
                set(&object, "documentListeners", listeners.as_ref());
                listeners
            });
        Self {
            object,
            documents,
            listeners,
        }
    }
}

impl AsRef<JsValue> for State {
    fn as_ref(&self) -> &JsValue {
        self.object.as_ref()
    }
}

thread_local! {
    static STATE: State = realm_value(
        &shared_key("layer/gesture-counter/state", 1), State::new, State::parse,
    );
}

/// Counts input in this document before its handlers run. Repeated calls,
/// including calls from compatible copies, install no additional listeners.
/// Call for both the layer's document and any other document hosting its trigger.
/// These listeners belong to the realm, not to an individual mounted layer.
pub(crate) fn listen_for_gestures(doc: &Document) -> Result<(), JsValue> {
    if STATE.with(|state| state.documents.has(doc)) {
        return Ok(());
    }
    let mut listeners = Vec::new();
    if let Some(view) = doc.default_view() {
        let press_view = view.clone();
        listeners.push(subscribe_input(
            &view,
            "pointerdown",
            move |event| {
                start_press(&press_view, &event)?;
                Ok(InputClaim::Continue)
            },
            first_options(),
        )?);
        listeners.push(listen_input(
            view.as_ref(),
            "pointerup",
            |_| {
                set_state("isDispatchingRelease", &JsValue::FALSE);
                Ok(())
            },
            InputListenerOptions::default(),
        )?);
    }
    for (name, callback) in [
        ("keydown", advance as fn(Event)),
        ("click", mark_clicked as fn(Event)),
    ] {
        listeners.push(listen_input(
            doc.as_ref(),
            name,
            move |event| {
                callback(event);
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                ..InputListenerOptions::default()
            },
        )?);
    }
    let stop = stop_subscriptions(listeners);
    STATE.with(|state| {
        state.listeners.set(doc, &stop);
        state.documents.add(doc);
    });
    Ok(())
}

/// Identifies the current press or keystroke across the listened documents.
pub(crate) fn current_gesture(doc: &Document) -> Result<u64, JsValue> {
    listen_for_gestures(doc)?;
    Ok(gesture().as_f64().unwrap_or(0.0) as u64)
}

/// Whether the current gesture's click has reached document capture.
pub(crate) fn current_gesture_has_clicked(doc: &Document) -> Result<bool, JsValue> {
    listen_for_gestures(doc)?;
    Ok(same_gesture("clickedGesture"))
}

/// Whether a press is still down, before the page observes its release.
pub(crate) fn is_press_in_flight(doc: &Document) -> Result<bool, JsValue> {
    listen_for_gestures(doc)?;
    Ok(state_property("pressPointerId").as_f64().is_some())
}

/// Whether the current release can still light-dismiss an auto popover.
/// A touchend cancelled by the click guard cannot light-dismiss it.
pub(crate) fn is_release_in_flight(doc: &Document) -> Result<bool, JsValue> {
    listen_for_gestures(doc)?;
    Ok(same_gesture("releasingGesture")
        && !(state_property("releasingPointerType")
            .as_string()
            .as_deref()
            == Some("touch")
            && is_touch_end_cancelled()))
}

fn advance(_: Event) {
    let next = gesture().as_f64().unwrap_or(0.0) + 1.0;
    set_state("gesture", &next.into());
}

fn start_press(fallback_view: &Window, event: &Event) -> Result<(), JsValue> {
    set_state("isDispatchingRelease", &JsValue::FALSE);
    clear_touch_end_mark();
    advance(event.clone());
    set_state("pressPointerId", &property(event.as_ref(), "pointerId"));
    if state_property("unsubscribePress").is_function() {
        return Ok(());
    }
    let view = property(event.as_ref(), "view")
        .dyn_into::<Window>()
        .unwrap_or_else(|_| fallback_view.clone());
    let mut listeners = Vec::new();
    for name in ["pointerup", "pointercancel"] {
        let release_view = view.clone();
        listeners.push(subscribe_input(
            &view,
            name,
            move |event| {
                end_press(&release_view, &event)?;
                Ok(InputClaim::Continue)
            },
            first_options(),
        )?);
    }
    listeners.push(subscribe_input(
        &view,
        "contextmenu",
        |_| {
            set_state("contextMenuGesture", &gesture());
            Ok(InputClaim::Continue)
        },
        first_options(),
    )?);
    set_state("unsubscribePress", &stop_subscriptions(listeners));
    Ok(())
}

fn end_press(view: &Window, event: &Event) -> Result<(), JsValue> {
    let is_release = event.type_() == "pointerup";
    let epoch = gesture();
    if is_release {
        set_state("releasingGesture", &epoch);
        set_state(
            "releasingPointerType",
            &property(event.as_ref(), "pointerType"),
        );
        set_state("isDispatchingRelease", &JsValue::TRUE);
    }
    set_state("pressPointerId", &JsValue::NULL);
    let stop = state_property("unsubscribePress");
    set_state("unsubscribePress", &JsValue::NULL);
    call_stop(&stop);
    if is_release {
        let callback: Closure<dyn Fn()> = Closure::own_aborting(move || {
            if Object::is(&state_property("releasingGesture"), &epoch) {
                set_state("releasingGesture", &JsValue::NULL);
            }
        });
        let callback = callback.into_js_value();
        if let Err(error) =
            view.set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), 0)
        {
            set_state("releasingGesture", &JsValue::NULL);
            return Err(error);
        }
    }
    Ok(())
}

fn is_release_activation(event: &Event) -> bool {
    state_property("isDispatchingRelease").as_bool() == Some(true)
        && property(event.as_ref(), "detail").as_f64() == Some(0.0)
}

fn mark_clicked(event: Event) {
    set_state("clickedGesture", &gesture());
    if same_gesture("releasingGesture") && !is_release_activation(&event) {
        set_state("releasingGesture", &JsValue::NULL);
    }
}

/// A pending after-release callback. Cancellation and drop release both the
/// click subscription and timer; a completed callback cannot run again.
#[must_use = "retain the handle until the release completes, or cancel it"]
pub(crate) struct AfterRelease(Rc<RefCell<PendingRelease>>);

struct PendingRelease {
    callback: Option<Box<dyn FnOnce()>>,
    click: Option<InputSubscription>,
    timer: Option<(Window, i32)>,
}

impl AfterRelease {
    /// Cancels without invoking the callback. Safe after completion too.
    pub(crate) fn cancel(&mut self) {
        let pending = take_pending(&self.0);
        drop(pending);
    }
}

impl Drop for AfterRelease {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Runs once at the release's own click (first in window capture), or next
/// task if no click arrives. `timer_view` supplies the timer even if `doc` has
/// no default view; normally it is the layer's document window.
pub(crate) fn after_release(
    doc: &Document,
    timer_view: &Window,
    callback: impl FnOnce() + 'static,
) -> Result<AfterRelease, JsValue> {
    let pending = Rc::new(RefCell::new(PendingRelease {
        callback: Some(Box::new(callback)),
        click: None,
        timer: None,
    }));
    let handle = AfterRelease(pending.clone());
    if let Some(view) = doc.default_view() {
        let weak = Rc::downgrade(&pending);
        let click = subscribe_input(
            &view,
            "click",
            move |event| {
                if is_release_activation(&event) {
                    return Ok(InputClaim::Continue);
                }
                if let Some(pending) = weak.upgrade() {
                    // End the release before a callback can ask to show again.
                    if same_gesture("releasingGesture") {
                        set_state("releasingGesture", &JsValue::NULL);
                    }
                    run_after_release(&pending);
                }
                Ok(InputClaim::Continue)
            },
            first_options(),
        )?;
        pending.borrow_mut().click = Some(click);
    }
    let weak = Rc::downgrade(&pending);
    let timer_callback: Closure<dyn Fn()> = Closure::own_aborting(move || {
        if let Some(pending) = weak.upgrade() {
            run_after_release(&pending);
        }
    });
    let timer_callback = timer_callback.into_js_value();
    let timer = timer_view
        .set_timeout_with_callback_and_timeout_and_arguments_0(timer_callback.unchecked_ref(), 0)?;
    pending.borrow_mut().timer = Some((timer_view.clone(), timer));
    Ok(handle)
}

fn take_pending(pending: &RefCell<PendingRelease>) -> Option<Box<dyn FnOnce()>> {
    let (callback, click, timer) = {
        let mut pending = pending.borrow_mut();
        (
            pending.callback.take(),
            pending.click.take(),
            pending.timer.take(),
        )
    };
    // Release borrows before unsubscription: removal can be reentrant.
    drop(click);
    if let Some((view, timer)) = timer {
        view.clear_timeout_with_handle(timer);
    }
    callback
}

fn run_after_release(pending: &RefCell<PendingRelease>) {
    if let Some(callback) = take_pending(pending) {
        callback();
    }
}

/// Claims a context-menu press only when it belongs to the current gesture.
pub(crate) fn claim_context_menu_press(layer: &Element) -> Result<(), JsValue> {
    let Some(doc) = layer.owner_document() else {
        return Ok(());
    };
    if is_press_in_flight(&doc)? && same_gesture("contextMenuGesture") {
        claim_press(layer, None, None)?;
    }
    Ok(())
}

/// Keeps the press that opened a layer from light-dismissing it at release.
/// The invoker retains its own release/click while the pointer is over it.
/// A claim ends on release, cancellation, layer close, or another capture owner.
/// Capture failures mean the pointer is already inactive and are harmless.
pub(crate) fn claim_press(
    layer: &Element,
    release_target: Option<&Element>,
    on_release: Option<Box<dyn FnOnce()>>,
) -> Result<(), JsValue> {
    let Some(doc) = layer.owner_document() else {
        return Ok(());
    };
    listen_for_gestures(&doc)?;
    let Some(pointer_id) = state_property("pressPointerId").as_f64() else {
        return Ok(());
    };
    let Some(view) = doc.default_view() else {
        return Ok(());
    };
    let old = state_property("claimedPress");
    if Object::is(&property(&old, "layer"), layer.as_ref())
        && property(&old, "pointerId").as_f64() == Some(pointer_id)
        && Object::is(&property(&old, "gesture"), &gesture())
    {
        return Ok(());
    }
    let claim = Object::new();
    set(&claim, "layer", layer.as_ref());
    set(&claim, "pointerId", &pointer_id.into());
    set(&claim, "gesture", &gesture());
    let capture = Rc::new(PressCapture {
        layer: layer.clone(),
        release_target: release_target.cloned(),
        pointer_id: pointer_id as i32,
        boxes: RefCell::new(None),
        target_box: RefCell::new(None),
    });
    let listeners = Rc::new(RefCell::new(Vec::new()));
    let on_release = Rc::new(RefCell::new(on_release));
    let is_stopped = Rc::new(Cell::new(false));
    let stop = {
        let claim = claim.clone();
        let listeners = listeners.clone();
        let on_release = on_release.clone();
        let is_stopped = is_stopped.clone();
        Rc::new(move || {
            if is_stopped.replace(true) {
                return None;
            }
            let subscriptions = listeners.borrow_mut().drain(..).collect::<Vec<_>>();
            if Object::is(&state_property("claimedPress"), claim.as_ref()) {
                set_state("claimedPress", &JsValue::NULL);
            }
            drop(subscriptions);
            on_release.borrow_mut().take()
        })
    };
    set_state("claimedPress", claim.as_ref());
    capture.hold(release_target.or(Some(layer)));

    // Keep partial installation local, so a DOM registration failure rolls it
    // back rather than leaving a claim with no release listener.
    let installed = (|| {
        let mut subscriptions = Vec::new();
        let follow = capture.clone();
        subscriptions.push(subscribe_input(
            &view,
            "pointermove",
            move |event| {
                if follow.matches(&event) {
                    let x = property(event.as_ref(), "clientX").as_f64();
                    let y = property(event.as_ref(), "clientY").as_f64();
                    if let (Some(x), Some(y)) = (x, y) {
                        follow.follow(x, y);
                    }
                }
                Ok(InputClaim::Continue)
            },
            InputSubscriptionOptions::default(),
        )?);
        let taker_capture = capture.clone();
        let stop_for_taker = stop.clone();
        subscriptions.push(subscribe_input(
            &view,
            "gotpointercapture",
            move |event| {
                if taker_capture.matches(&event)
                    && !taker_capture.is_target(&event, &taker_capture.layer)
                    && !taker_capture
                        .release_target
                        .as_ref()
                        .is_some_and(|target| taker_capture.is_target(&event, target))
                {
                    drop(stop_for_taker());
                }
                Ok(InputClaim::Continue)
            },
            InputSubscriptionOptions::default(),
        )?);
        for name in ["pointerup", "pointercancel"] {
            let end_capture = capture.clone();
            let end = stop.clone();
            subscriptions.push(subscribe_input(
                &view,
                name,
                move |event| {
                    if end_capture.matches(&event) {
                        let callback = end();
                        if event.type_() == "pointerup"
                            && let Some(callback) = callback
                        {
                            callback();
                        }
                    }
                    Ok(InputClaim::Continue)
                },
                InputSubscriptionOptions::default(),
            )?);
        }
        for name in ["scroll", "resize"] {
            let invalidate = capture.clone();
            subscriptions.push(subscribe_input(
                &view,
                name,
                move |_| {
                    invalidate.invalidate();
                    Ok(InputClaim::Continue)
                },
                InputSubscriptionOptions::default(),
            )?);
        }
        let toggle_capture = capture.clone();
        let stop_on_toggle = stop.clone();
        subscriptions.push(listen_input(
            layer.as_ref(),
            "toggle",
            move |event| {
                if toggle_capture.is_target(&event, &toggle_capture.layer)
                    && property(event.as_ref(), "newState").as_string().as_deref() == Some("closed")
                {
                    toggle_capture.hold(None);
                    drop(stop_on_toggle());
                } else {
                    toggle_capture.invalidate();
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                ..InputListenerOptions::default()
            },
        )?);
        Ok::<_, JsValue>(subscriptions)
    })();
    match installed {
        Ok(subscriptions) => {
            if is_stopped.get() {
                drop(subscriptions);
            } else {
                *listeners.borrow_mut() = subscriptions;
            }
            Ok(())
        }
        Err(error) => {
            capture.hold(None);
            drop(stop());
            Err(error)
        }
    }
}

struct PressCapture {
    layer: Element,
    release_target: Option<Element>,
    pointer_id: i32,
    boxes: RefCell<Option<Vec<Rect>>>,
    target_box: RefCell<Option<Rect>>,
}

impl PressCapture {
    fn matches(&self, event: &Event) -> bool {
        property(event.as_ref(), "pointerId").as_f64() == Some(f64::from(self.pointer_id))
    }

    fn is_target(&self, event: &Event, element: &Element) -> bool {
        event
            .target()
            .is_some_and(|target| Object::is(target.as_ref(), element.as_ref()))
    }

    fn hold(&self, holder: Option<&Element>) {
        if let Some(holder) = holder {
            let _ = holder
                .unchecked_ref::<CaptureElement>()
                .capture(self.pointer_id);
            return;
        }
        for element in [Some(&self.layer), self.release_target.as_ref()]
            .into_iter()
            .flatten()
        {
            let element: &CaptureElement = element.unchecked_ref();
            if element.has_capture(self.pointer_id).unwrap_or(false) {
                let _ = element.release_capture(self.pointer_id);
            }
        }
    }

    fn invalidate(&self) {
        *self.boxes.borrow_mut() = None;
        *self.target_box.borrow_mut() = None;
    }

    fn follow(&self, x: f64, y: f64) {
        let is_over_layer = {
            let mut boxes = self.boxes.borrow_mut();
            let boxes = boxes.get_or_insert_with(|| {
                let mut boxes = vec![Rect::read(&self.layer)];
                if let Ok(nested) = self.layer.query_selector_all(":popover-open") {
                    boxes.extend((0..nested.length()).filter_map(|index| {
                        let element = nested.item(index)?.unchecked_into::<Element>();
                        Some(Rect::read(&element))
                    }));
                }
                boxes
            });
            boxes.iter().any(|rect| rect.contains(x, y))
        };
        if is_over_layer {
            self.hold(None);
            return;
        }
        if let Some(target) = &self.release_target {
            let is_over_target = self
                .target_box
                .borrow_mut()
                .get_or_insert_with(|| Rect::read(target))
                .contains(x, y);
            if is_over_target {
                self.hold(Some(target));
                return;
            }
        }
        self.hold(Some(&self.layer));
    }
}

struct Rect {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl Rect {
    fn read(element: &Element) -> Self {
        let bounds = element.unchecked_ref::<CaptureElement>().bounds();
        let coordinate = |name| property(&bounds, name).as_f64().unwrap_or(f64::NAN);
        Self {
            left: coordinate("left"),
            right: coordinate("right"),
            top: coordinate("top"),
            bottom: coordinate("bottom"),
        }
    }

    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

fn first_options() -> InputSubscriptionOptions {
    InputSubscriptionOptions {
        is_first: true,
        ..InputSubscriptionOptions::default()
    }
}

fn gesture() -> JsValue {
    state_property("gesture")
}

fn same_gesture(name: &str) -> bool {
    Object::is(&state_property(name), &gesture())
}

fn state_property(name: &str) -> JsValue {
    STATE.with(|state| property(state.as_ref(), name))
}

fn set_state(name: &str, value: &JsValue) {
    STATE.with(|state| set(state.as_ref(), name, value));
}

fn property(value: &JsValue, name: &str) -> JsValue {
    // Reading an optional claim must not try Reflect.get on null/undefined.
    if !value.is_object() {
        return JsValue::UNDEFINED;
    }
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn set(value: &JsValue, name: &str, field: &JsValue) {
    let _ = Reflect::set(value, &name.into(), field);
}

fn stop_subscriptions(subscriptions: Vec<InputSubscription>) -> JsValue {
    let mut subscriptions = Some(subscriptions);
    let stop: Closure<dyn FnMut()> = Closure::own_aborting(move || {
        drop(subscriptions.take());
    });
    stop.into_js_value()
}

fn call_stop(stop: &JsValue) {
    if let Some(stop) = stop.dyn_ref::<Function>() {
        let _ = stop.call0(&JsValue::UNDEFINED);
    }
}
