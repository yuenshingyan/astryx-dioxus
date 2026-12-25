//! Document-owned hosts shared by compatible Rust/WASM copies of Astryx.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::Document;
use web_sys::Element;
use web_sys::js_sys::{Function, WeakMap};

use crate::utils::shared_realm::{realm_value, shared_key};

use super::gesture_host::{GestureAttachment, GestureHost};
use super::types::{PanGestureAxis, PanGestureEvent, PanGestureState, Point};

thread_local! {
    static HOSTS: RefCell<Vec<Weak<GestureHost>>> = const { RefCell::new(Vec::new()) };
    // Version 2 carries a native pan-attachment endpoint. Version 1 carried a
    // JavaScript recognizer object, whose heap cannot cross WASM instances.
    static ENDPOINTS: WeakMap<Document, JsValue> = realm_value(
        &shared_key("gestures/host", 2),
        WeakMap::new_typed,
        |value| value.dyn_into().ok(),
    );
}

pub(super) fn get_gesture_host(document: &Document) -> Option<Rc<GestureHost>> {
    HOSTS.with(|hosts| {
        let mut hosts = hosts.borrow_mut();
        hosts.retain(|host| host.strong_count() > 0);
        hosts
            .iter()
            .filter_map(Weak::upgrade)
            .find(|host| host.document() == document)
    })
}

pub(super) fn register_gesture_host(host: &Rc<GestureHost>) {
    HOSTS.with(|hosts| hosts.borrow_mut().push(Rc::downgrade(host)));
    let weak = Rc::downgrade(host);
    let endpoint =
        Closure::<dyn Fn(Element, JsValue, Function) -> Result<JsValue, JsValue>>::own_aborting(
            move |element: Element, axis: JsValue, callback: Function| {
                let Some(host) = weak.upgrade() else {
                    return Ok(JsValue::NULL);
                };
                let axis = parse_axis(axis)?;
                let error_host = Rc::downgrade(&host);
                let listener = Rc::new(move |event: PanGestureEvent| {
                    if let Err(error) = callback.call5(
                        &JsValue::UNDEFINED,
                        &state_name(event.state).into(),
                        &event.translation.x.into(),
                        &event.translation.y.into(),
                        &event.velocity.x.into(),
                        &event.velocity.y.into(),
                    ) && let Some(host) = error_host.upgrade()
                    {
                        host.report_callback_error(error);
                    }
                });
                let attachment = GestureHost::attach_local(&host, &element, axis, listener)?;
                let detach = Closure::<dyn Fn() -> Result<(), JsValue>>::own_aborting(move || {
                    attachment.detach()
                });
                Ok(detach.into_js_value())
            },
        );
    ENDPOINTS.with(|endpoints| endpoints.set(host.document(), &endpoint.into_js_value()));
}

pub(super) fn attach_existing_host(
    document: &Document,
    element: &Element,
    axis: Option<PanGestureAxis>,
    listener: Rc<dyn Fn(PanGestureEvent)>,
) -> Result<Option<GestureAttachment>, JsValue> {
    if get_gesture_host(document).is_some() {
        return Ok(None);
    }
    let endpoint = ENDPOINTS.with(|endpoints| endpoints.get_checked(document));
    let Some(endpoint) = endpoint.and_then(|value| value.dyn_into::<Function>().ok()) else {
        return Ok(None);
    };
    let callback =
        Closure::<dyn Fn(String, f64, f64, f64, f64) -> Result<(), JsValue>>::own_aborting(
            move |state: String, x: f64, y: f64, vx: f64, vy: f64| {
                let state = match state.as_str() {
                    "began" => PanGestureState::Began,
                    "changed" => PanGestureState::Changed,
                    "ended" => PanGestureState::Ended,
                    "cancelled" => PanGestureState::Cancelled,
                    _ => {
                        return Err(JsValue::from_str(
                            "The shared gesture host returned an unknown pan state",
                        ));
                    }
                };
                if ![x, y, vx, vy].into_iter().all(f64::is_finite) {
                    return Err(JsValue::from_str(
                        "The shared gesture host returned a nonfinite pan report",
                    ));
                }
                listener(PanGestureEvent {
                    state,
                    translation: Point { x, y },
                    velocity: Point { x: vx, y: vy },
                });
                Ok(())
            },
        )
        .into_js_value();
    let axis = axis.map_or(JsValue::NULL, |axis| match axis {
        PanGestureAxis::X => "x".into(),
        PanGestureAxis::Y => "y".into(),
    });
    let detached = endpoint.call3(&JsValue::UNDEFINED, element.as_ref(), &axis, &callback)?;
    if detached.is_null() {
        return Ok(None);
    }
    let detach = detached.dyn_into::<Function>()?;
    Ok(Some(GestureAttachment::remote(detach, callback)))
}

fn parse_axis(axis: JsValue) -> Result<Option<PanGestureAxis>, JsValue> {
    if axis.is_null_or_undefined() {
        return Ok(None);
    }
    match axis.as_string().as_deref() {
        Some("x") => Ok(Some(PanGestureAxis::X)),
        Some("y") => Ok(Some(PanGestureAxis::Y)),
        _ => Err(JsValue::from_str("A shared pan axis must be x, y, or null")),
    }
}

fn state_name(state: PanGestureState) -> &'static str {
    match state {
        PanGestureState::Began => "began",
        PanGestureState::Changed => "changed",
        PanGestureState::Ended => "ended",
        PanGestureState::Cancelled => "cancelled",
    }
}
