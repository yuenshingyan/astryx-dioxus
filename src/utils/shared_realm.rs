//! Meta Astryx `utils/sharedRealm.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`. This namespace is private to the Dioxus port.

#![cfg(target_arch = "wasm32")]

use wasm_bindgen::JsValue;
use web_sys::js_sys::{Object, Reflect, Symbol, global};

pub(crate) fn shared_key(name: &str, version: u32) -> Symbol {
    Symbol::for_(&format!("astryx.dioxus.shared/{name}/v{version}"))
}

/// Compatible copies join an existing registry; a rejected collision stays untouched.
pub(crate) fn realm_value<T>(
    key: &Symbol,
    create: impl FnOnce() -> T,
    accept: impl FnOnce(JsValue) -> Option<T>,
) -> T
where
    T: AsRef<JsValue>,
{
    let realm = global();
    if Object::has_own(&realm, key.as_ref()) {
        return Reflect::get(&realm, key.as_ref())
            .ok()
            .and_then(accept)
            .unwrap_or_else(create);
    }
    let value = create();
    let _ = Reflect::set(&realm, key.as_ref(), value.as_ref());
    value
}
