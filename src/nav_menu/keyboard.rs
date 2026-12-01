use std::any::Any;
use std::rc::Rc;

use dioxus::html::input_data::decode_key_location;
use dioxus::html::{
    Code, HasKeyboardData, Key, KeyboardData, Location, Modifiers, ModifiersInteraction,
};
use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::KeyboardEvent as DomKeyboardEvent;
use web_sys::js_sys::Reflect;

use crate::hooks::use_clickable_container::native::{apply_cancellation, use_native_listener};

struct NativeKeyData(DomKeyboardEvent);

impl HasKeyboardData for NativeKeyData {
    fn key(&self) -> Key {
        self.0.key().parse().unwrap_or(Key::Unidentified)
    }

    fn code(&self) -> Code {
        self.0.code().parse().unwrap_or(Code::Unidentified)
    }

    fn location(&self) -> Location {
        decode_key_location(self.0.location() as usize)
    }

    fn is_auto_repeating(&self) -> bool {
        self.0.repeat()
    }

    fn is_composing(&self) -> bool {
        self.0.is_composing()
    }

    fn as_any(&self) -> &dyn Any {
        &self.0
    }
}

impl ModifiersInteraction for NativeKeyData {
    fn modifiers(&self) -> Modifiers {
        let mut modifiers = Modifiers::empty();
        modifiers.set(Modifiers::ALT, self.0.alt_key());
        modifiers.set(Modifiers::CONTROL, self.0.ctrl_key());
        modifiers.set(Modifiers::META, self.0.meta_key());
        modifiers.set(Modifiers::SHIFT, self.0.shift_key());
        modifiers
    }
}

pub(super) fn use_key_down_capture(
    owner: &str,
    handler: Option<EventHandler<KeyboardEvent>>,
) -> EventHandler<MountedEvent> {
    let capture = use_callback(move |event: web_sys::Event| {
        let (Some(handler), Some(key)) = (handler, event.dyn_ref::<DomKeyboardEvent>()) else {
            return;
        };
        let wrapped = Event::new(
            Rc::new(KeyboardData::new(NativeKeyData(key.clone()))),
            event.bubbles(),
        );
        if event.default_prevented() {
            wrapped.prevent_default();
        }
        handler.call(wrapped.clone());
        apply_cancellation(&wrapped, &event);
    });
    let selector = format!("[data-astryx-nav-menu-owner=\"{owner}\"]");
    use_native_listener(selector, "keydown", true, capture)
}

pub(super) fn call_key_down(handler: Option<EventHandler<KeyboardEvent>>, event: KeyboardEvent) {
    let data = event.data();
    let native = data.downcast::<DomKeyboardEvent>();
    let was_prevented =
        !event.default_action_enabled() || native.is_some_and(|key| key.default_prevented());
    if let Some(handler) = handler {
        handler.call(event.clone());
    }
    if was_prevented {
        // The renderer only applies Dioxus cancellation to the DOM event after
        // all delegated handlers return. Record what was set before this boundary.
        if let Some(native) = native {
            let _ = Reflect::set(
                native.as_ref(),
                &JsValue::from_str("astryxNavMenuPreventedBeforeBubble"),
                &JsValue::TRUE,
            );
        }
    }
}
