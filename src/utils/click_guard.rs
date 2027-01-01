//! Meta Astryx `utils/clickGuard.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`. This is the shared document owner, not a host hold:
//! detaching a gesture host must not drop a guard armed by its final release.

#![cfg(target_arch = "wasm32")]

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Map, Object, Reflect, WeakMap};
use web_sys::{Document, Event, Window};

use crate::private_attributes::haptic_switch::is_haptic_switch;

use super::input_stream::{
    InputClaim, InputSubscription, InputSubscriptionOptions, subscribe_input,
};
use super::shared_realm::{realm_value, shared_key};

pub(crate) const CLICK_GUARD_WINDOW_MS: i32 = 400;

/// The gesture host's release options. Menu-only touchend cancellation and
/// permanent-listener installation are not part of this runtime's caller API.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ClickGuardOptions {
    /// Also swallow the claimed touch's compatibility mousedown and mouseup.
    pub(crate) takes_late_mouse: bool,
}

struct GuardState {
    object: Object,
    guards: Map,
    staying_click_listeners: WeakMap<Window, JsValue>,
}

impl GuardState {
    fn new() -> Self {
        let guards = Map::new();
        let staying_click_listeners = WeakMap::new_typed();
        let object = Object::new();
        set(&object, "guards", guards.as_ref());
        set(
            &object,
            "stayingClickListeners",
            staying_click_listeners.as_ref(),
        );
        set(&object, "unguardedDepth", &0.into());
        Self {
            object,
            guards,
            staying_click_listeners,
        }
    }

    fn parse(value: JsValue) -> Option<Self> {
        let guards = property(&value, "guards").dyn_into().ok()?;
        let staying_click_listeners = property(&value, "stayingClickListeners").dyn_into().ok()?;
        property(&value, "unguardedDepth").as_f64()?;
        Some(Self {
            object: value.dyn_into().ok()?,
            guards,
            staying_click_listeners,
        })
    }
}

impl AsRef<JsValue> for GuardState {
    fn as_ref(&self) -> &JsValue {
        self.object.as_ref()
    }
}

thread_local! {
    static STATE: GuardState = realm_value(
        &shared_key("click-guard", 1), GuardState::new, GuardState::parse,
    );
}

/// Arm the next browser click for this document. Replaces an earlier arm.
/// On installation failure, rolls back listeners and returns the DOM error.
/// The guard remains owned by the realm until a click, new press, or expiry.
pub(crate) fn arm_click_guard(doc: &Document, options: ClickGuardOptions) -> Result<(), JsValue> {
    let Some(view) = doc.default_view() else {
        return Ok(());
    };
    disarm_click_guard(doc);
    let guard = Object::new();
    let unsubscribers = Array::new();
    set(&guard, "unsubscribers", unsubscribers.as_ref());
    set(&guard, "timer", &JsValue::NULL);
    // Upstream records have these same fields. The extra view makes cleanup
    // independent of the caller's realm and of a later document detachment.
    set(&guard, "view", view.as_ref());
    STATE.with(|state| state.guards.set(doc.as_ref(), guard.as_ref()));
    let result = install(doc, &view, &guard, &unsubscribers, options);
    if result.is_err() {
        disarm_if_current(doc, &guard);
    }
    result
}

fn install(
    doc: &Document,
    view: &Window,
    guard: &Object,
    unsubscribers: &Array,
    options: ClickGuardOptions,
) -> Result<(), JsValue> {
    if !STATE.with(|state| state.staying_click_listeners.has(view)) {
        let doc = doc.clone();
        keep_subscription(
            unsubscribers,
            subscribe_input(
                view,
                "click",
                move |event| {
                    if !is_armed(&doc) || is_exempt(&event) {
                        return Ok(InputClaim::Continue);
                    }
                    swallow(&event);
                    disarm_click_guard(&doc);
                    Ok(InputClaim::Claim)
                },
                cancelling_options(),
            )?,
        );
    }
    let next_press_doc = doc.clone();
    keep_subscription(
        unsubscribers,
        subscribe_input(
            view,
            "pointerdown",
            move |_| {
                disarm_click_guard(&next_press_doc);
                Ok(InputClaim::Continue)
            },
            InputSubscriptionOptions {
                is_first: true,
                ..InputSubscriptionOptions::default()
            },
        )?,
    );
    if options.takes_late_mouse {
        for event_type in ["mousedown", "mouseup"] {
            let doc = doc.clone();
            keep_subscription(
                unsubscribers,
                subscribe_input(
                    view,
                    event_type,
                    move |event| {
                        if !is_armed(&doc) || is_exempt(&event) {
                            return Ok(InputClaim::Continue);
                        }
                        swallow(&event);
                        Ok(InputClaim::Claim)
                    },
                    cancelling_options(),
                )?,
            );
        }
    }
    let timer_doc = doc.clone();
    let timer_guard = guard.clone();
    let callback: Closure<dyn Fn()> = Closure::own_aborting(move || {
        disarm_if_current(&timer_doc, &timer_guard);
    });
    // JS owns this closure, including when clearTimeout cancels its invocation.
    // Unlike a forgotten Rust closure, it can then be reclaimed by the browser.
    let callback = callback.into_js_value();
    let timer = view.set_timeout_with_callback_and_timeout_and_arguments_0(
        callback.unchecked_ref(),
        CLICK_GUARD_WINDOW_MS,
    )?;
    set(guard, "timer", &timer.into());
    Ok(())
}

fn cancelling_options() -> InputSubscriptionOptions {
    InputSubscriptionOptions {
        can_cancel: true,
        // stopImmediatePropagation stops native listeners, not the other
        // subscribers of inputStream's one native listener. Claim those too.
        is_first: true,
    }
}

fn keep_subscription(unsubscribers: &Array, subscription: InputSubscription) {
    let mut subscription = Some(subscription);
    let stop: Closure<dyn FnMut()> = Closure::own_aborting(move || {
        // Take before dropping: cleanup stays idempotent under reentrant dispatch.
        drop(subscription.take());
    });
    unsubscribers.push(&stop.into_js_value());
}

fn is_armed(doc: &Document) -> bool {
    STATE.with(|state| state.guards.has(doc.as_ref()))
}

fn disarm_if_current(doc: &Document, guard: &Object) {
    let is_current =
        STATE.with(|state| Object::is(&state.guards.get(doc.as_ref()), guard.as_ref()));
    if is_current {
        disarm_click_guard(doc);
    }
}

/// Remove this document's guard, if any. Safe to call repeatedly or in dispatch.
pub(crate) fn disarm_click_guard(doc: &Document) {
    let guard = STATE.with(|state| {
        let guard = state.guards.get_checked(doc.as_ref())?;
        // Delete before invoking any cleanup; a reentrant arm is a new guard.
        state.guards.delete(doc.as_ref());
        Some(guard)
    });
    let Some(guard) = guard else {
        return;
    };
    let timer = property(&guard, "timer").as_f64();
    let view = property(&guard, "view")
        .dyn_into::<Window>()
        .ok()
        .or_else(|| doc.default_view());
    set(&guard, "timer", &JsValue::NULL);
    if let (Some(timer), Some(view)) = (timer, view) {
        view.clear_timeout_with_handle(timer as i32);
    }
    if let Ok(stops) = property(&guard, "unsubscribers").dyn_into::<Array>() {
        let snapshot = stops.slice(0, stops.length());
        stops.set_length(0);
        for stop in snapshot
            .iter()
            .filter_map(|stop| stop.dyn_into::<Function>().ok())
        {
            let _ = stop.call0(&JsValue::UNDEFINED);
        }
    }
}

/// Run synchronous replay/retargeted dispatch without consuming an armed guard.
/// Nested calls share the exemption across compatible copies of the runtime.
pub(crate) fn without_click_guard<T>(dispatch: impl FnOnce() -> T) -> T {
    struct RestoreDepth;

    impl Drop for RestoreDepth {
        fn drop(&mut self) {
            change_depth(-1.0);
        }
    }

    change_depth(1.0);
    let _restore = RestoreDepth;
    dispatch()
}

fn change_depth(delta: f64) {
    STATE.with(|state| {
        let depth = property(state.as_ref(), "unguardedDepth")
            .as_f64()
            .unwrap_or(0.0);
        set(state.as_ref(), "unguardedDepth", &(depth + delta).into());
    });
}

fn is_exempt(event: &Event) -> bool {
    property(event.as_ref(), "detail").as_f64() == Some(0.0)
        || STATE.with(|state| {
            property(state.as_ref(), "unguardedDepth")
                .as_f64()
                .is_some_and(|depth| depth > 0.0)
        })
        || is_haptic_switch(event.target().as_ref())
}

fn swallow(event: &Event) {
    event.prevent_default();
    event.stop_immediate_propagation();
}

fn property(object: &JsValue, name: &str) -> JsValue {
    Reflect::get(object, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn set(object: &JsValue, name: &str, value: &JsValue) {
    let _ = Reflect::set(object, &name.into(), value);
}
