use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsError, JsValue};
use web_sys::js_sys::{Array, Function, Map, Object, Reflect};
use web_sys::{Event, Window};

use super::native::{AbortController, listen_native, options, unlisten_native};
use super::policy::{deliver, first_insert_index, is_press_end};
use super::{
    InputClaim, InputSubscription, REGISTRY, property, record, report_input_error, set_property,
};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct InputSubscriptionOptions {
    /// Allow the shared native listener to call `preventDefault`.
    pub(crate) can_cancel: bool,
    /// Deliver before ordinary subscribers, in registration order, and allow claiming.
    pub(crate) is_first: bool,
}

/// Subscribe to the shared native capture listener for this event type and window.
/// History is updated before delivery. Callback errors are reported without stopping
/// other subscribers, and only a first subscriber may claim the event.
pub(crate) fn subscribe_input(
    view: &Window,
    event_type: &str,
    listener: impl Fn(Event) -> Result<InputClaim, JsValue> + 'static,
    config: InputSubscriptionOptions,
) -> Result<InputSubscription, JsValue> {
    let callback: Closure<dyn Fn(Event) -> Result<bool, JsValue>> =
        Closure::own_aborting(move |event| listener(event).map(|claim| claim == InputClaim::Claim));
    let subscriber = record([
        ("listener", callback.as_ref()),
        ("cancels", &config.can_cancel.into()),
        ("isFirst", &config.is_first.into()),
    ]);
    let key = JsValue::from_str(event_type);
    let channels = REGISTRY.with(|registry| {
        registry.streams.get_checked(view).map_or_else(
            || {
                let channels = Map::new();
                registry.streams.set(view, channels.as_ref());
                channels
            },
            JsCast::unchecked_into::<Map>,
        )
    });
    let channel = channels.get_checked(&key).unwrap_or_else(|| {
        let subscribers = Array::new();
        let channel = record([
            ("subscribers", subscribers.as_ref()),
            ("native", &JsValue::NULL),
            ("lifetime", &JsValue::NULL),
        ]);
        channels.set(&key, channel.as_ref());
        channel.into()
    });
    let subscribers = subscribers(&channel);
    if let Some(index) = first_insert_index(
        config.is_first,
        subscribers.iter().map(|other| is_first(&other)),
    ) {
        subscribers.splice(index as u32, 0, subscriber.as_ref());
    } else {
        subscribers.push(subscriber.as_ref());
    }
    if let Err(error) = register_channel(view, event_type, &channel, &subscribers) {
        remove_subscriber(&subscribers, &subscriber);
        if subscribers.length() == 0 {
            channels.delete(&key);
        }
        return Err(error);
    }

    let view = view.clone();
    let event_type = event_type.to_owned();
    Ok(InputSubscription::new(move || {
        remove_subscriber(&subscribers, &subscriber);
        if let Err(error) = register_channel(&view, &event_type, &channel, &subscribers) {
            report_input_error(error);
        }
        if subscribers.length() == 0 {
            channels.delete(&key);
            if is_press_end(&event_type) {
                REGISTRY.with(|registry| registry.down_presses.delete(&view));
            }
        }
        drop(callback);
    }))
}

fn subscribers(channel: &JsValue) -> Array {
    property(channel, "subscribers").unchecked_into()
}

fn is_first(subscriber: &JsValue) -> bool {
    property(subscriber, "isFirst").as_bool() == Some(true)
}

fn remove_subscriber(subscribers: &Array, subscriber: &Object) {
    let index = subscribers.index_of(subscriber.as_ref(), 0);
    if index >= 0 {
        subscribers.splice_many(index as u32, 1, &[]);
    }
}

fn register_channel(
    view: &Window,
    event_type: &str,
    channel: &JsValue,
    subscribers: &Array,
) -> Result<(), JsValue> {
    let native = property(channel, "native");
    let lifetime = property(channel, "lifetime");
    let old_listener = property(&native, "listener").dyn_into::<Function>().ok();
    if subscribers.length() == 0 {
        set_property(channel, "native", &JsValue::NULL);
        set_property(channel, "lifetime", &JsValue::NULL);
        let unregister = old_listener.as_ref().map_or(Ok(()), |listener| {
            unlisten_native(view, event_type, listener, true)
        });
        let abort = if lifetime.is_null() {
            Ok(())
        } else {
            lifetime.unchecked_into::<AbortController>().abort()
        };
        return unregister.and(abort);
    }

    let cancels = subscribers
        .iter()
        .any(|subscriber| property(&subscriber, "cancels").as_bool() == Some(true));
    if old_listener.is_some() && property(&native, "cancels").as_bool() == Some(cancels) {
        return Ok(());
    }
    let controller = if lifetime.is_null() {
        let constructor: Function = property(view.as_ref(), "AbortController")
            .dyn_into()
            .map_err(|_| JsError::new("Input window has no AbortController constructor"))?;
        Reflect::construct(&constructor, &Array::new())?.unchecked_into::<AbortController>()
    } else {
        lifetime.unchecked_into()
    };
    let callback: Closure<dyn Fn(Event)> = Closure::own_aborting(dispatch_channel);
    let listener: &Function = callback.as_ref().unchecked_ref();
    let signal = controller.signal();
    // Keep the old registration if the replacement cannot be installed.
    if let Err(error) = listen_native(
        view,
        event_type,
        listener,
        &options(true, !cancels, Some(&signal)),
    ) {
        if old_listener.is_none() {
            let _ = controller.abort();
        }
        return Err(error);
    }
    if let Some(old_listener) = old_listener
        && let Err(error) = unlisten_native(view, event_type, &old_listener, true)
    {
        let _ = unlisten_native(view, event_type, listener, true);
        return Err(error);
    }
    // No window, channel, or subscriber is captured by this callback. A different
    // copy may detach it; after removal the browser can collect it independently.
    let listener = callback.into_js_value();
    let native = record([("listener", &listener), ("cancels", &cancels.into())]);
    set_property(channel, "native", native.as_ref());
    set_property(channel, "lifetime", controller.as_ref());
    Ok(())
}

fn dispatch_channel(event: Event) {
    let Some(target) = event.current_target() else {
        return;
    };
    // This callback is registered only on a Window; instanceof would reject iframes.
    let view: &Window = target.unchecked_ref();
    let subscribers = REGISTRY.with(|registry| {
        let channels: Map = registry.streams.get_checked(view)?.unchecked_into();
        let channel = channels.get_checked(&event.type_().into())?;
        registry.record_event(view, &event);
        Some(subscribers(&channel))
    });
    let Some(subscribers) = subscribers else {
        return;
    };
    let snapshot = subscribers.slice(0, subscribers.length());
    let event: &JsValue = event.as_ref();
    deliver(
        snapshot.iter(),
        |subscriber| subscribers.includes(subscriber, 0),
        |subscriber| {
            let Ok(listener) = property(subscriber, "listener").dyn_into::<Function>() else {
                return (false, InputClaim::Continue);
            };
            let claim = match listener.call1(subscriber, event) {
                Ok(value) if value.as_bool() == Some(true) => InputClaim::Claim,
                Ok(_) => InputClaim::Continue,
                Err(error) => {
                    report_input_error(error);
                    InputClaim::Continue
                }
            };
            (is_first(subscriber), claim)
        },
    );
}
