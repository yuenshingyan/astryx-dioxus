#[cfg(any(target_arch = "wasm32", test))]
use std::cell::RefCell;
#[cfg(any(target_arch = "wasm32", test))]
use std::collections::HashSet;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Array, Function, Reflect, global};

#[cfg(any(debug_assertions, target_arch = "wasm32", test))]
pub(crate) fn format_dev_message(component: &str, message: &str) -> String {
    format!("{component}: {message}")
}

/// Emits a development-only `Component: message` warning from any context.
///
/// Each call warns independently. Use the warning hook instead during render;
/// do not use this helper for user-facing feedback or runtime error handling.
#[inline]
pub fn dev_warn(component: &str, message: &str) {
    #[cfg(all(debug_assertions, target_arch = "wasm32"))]
    dev_warn_with_args(component, message, &[]);
    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
    eprintln!("{}", format_dev_message(component, message));
    #[cfg(not(debug_assertions))]
    let _ = (component, message);
}

/// Diagnostics tied to one owner. Identical keys warn only once for that owner.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Default)]
pub(crate) struct DevWarnings {
    warned: RefCell<HashSet<String>>,
}

#[cfg(any(target_arch = "wasm32", test))]
impl DevWarnings {
    pub(crate) fn warn(&self, component: &str, message: &str, key: Option<&str>) {
        if cfg!(debug_assertions)
            && self
                .warned
                .borrow_mut()
                .insert(key.unwrap_or(message).to_owned())
        {
            dev_warn(component, message);
        }
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WARNED_KEYS: RefCell<HashSet<String>> = RefCell::default();
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn warn_once(key: &str, component: &str, message: &str) {
    warn_once_with_args(key, component, message, &[]);
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn dev_warn_with_args(component: &str, message: &str, args: &[JsValue]) {
    if cfg!(debug_assertions) {
        log_console("warn", component, message, args);
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn warn_once_with_args(key: &str, component: &str, message: &str, args: &[JsValue]) {
    if cfg!(debug_assertions) && WARNED_KEYS.with(|keys| keys.borrow_mut().insert(key.to_owned())) {
        log_console("warn", component, message, args);
    }
}

/// Runtime failures reach the browser console in release builds too.
#[cfg(target_arch = "wasm32")]
pub(crate) fn dev_error(component: &str, message: &str, args: &[JsValue]) {
    log_console("error", component, message, args);
}

#[cfg(target_arch = "wasm32")]
fn log_console(method: &str, component: &str, message: &str, args: &[JsValue]) {
    let realm = global();
    let Some(console) = Reflect::get(&realm, &"console".into()).ok() else {
        return;
    };
    let Some(error) = Reflect::get(&console, &method.into())
        .ok()
        .and_then(|error| error.dyn_into::<Function>().ok())
    else {
        return;
    };
    let values = Array::of1(&format_dev_message(component, message).into());
    for value in args {
        values.push(value);
    }
    let _ = error.apply(&console, &values);
}

#[cfg(test)]
mod tests {
    use super::{DevWarnings, format_dev_message};

    #[test]
    fn formatting_preserves_component_and_message() {
        assert_eq!(
            format_dev_message("Motion", "Invalid role"),
            "Motion: Invalid role"
        );
    }

    #[test]
    fn per_owner_keys_do_not_merge_distinct_owners() {
        let first = DevWarnings::default();
        first.warn("Motion", "First", Some("same"));
        first.warn("Motion", "Second", Some("same"));
        first.warn("Motion", "Different", None);
        let second = DevWarnings::default();
        second.warn("Motion", "First", Some("same"));
        let (first_count, second_count) = if cfg!(debug_assertions) {
            (2, 1)
        } else {
            (0, 0)
        };
        assert_eq!(first.warned.borrow().len(), first_count);
        assert_eq!(second.warned.borrow().len(), second_count);
    }
}
