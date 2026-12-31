//! Realm-shared leaf from Astryx utils/touchEndMark.ts.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Object, Reflect};

use super::shared_realm::{realm_value, shared_key};

thread_local! {
    static MARK: Object = realm_value(
        &shared_key("utils/touch-end-mark/state", 1),
        || {
            let mark = Object::new();
            let _ = Reflect::set(&mark, &"isSet".into(), &JsValue::FALSE);
            mark
        },
        |value| {
            Reflect::get(&value, &"isSet".into()).ok()?.as_bool()?;
            value.dyn_into().ok()
        },
    );
}

pub(crate) fn mark_touch_end_cancelled() {
    MARK.with(|mark| {
        let _ = Reflect::set(mark, &"isSet".into(), &JsValue::TRUE);
    });
}

pub(crate) fn is_touch_end_cancelled() -> bool {
    MARK.with(|mark| {
        Reflect::get(mark, &"isSet".into())
            .ok()
            .and_then(|value| value.as_bool())
            == Some(true)
    })
}

pub(crate) fn clear_touch_end_mark() {
    MARK.with(|mark| {
        let _ = Reflect::set(mark, &"isSet".into(), &JsValue::FALSE);
    });
}
