#[cfg(all(debug_assertions, target_arch = "wasm32"))]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = warn)]
    fn console_warn(message: &str);
}

/// Emits a development-only `Component: message` warning from any context.
///
/// Each call warns independently. Use the warning hook instead during render;
/// do not use this helper for user-facing feedback or runtime error handling.
#[inline]
pub fn dev_warn(component: &str, message: &str) {
    #[cfg(all(debug_assertions, target_arch = "wasm32"))]
    console_warn(&format!("{component}: {message}"));
    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
    eprintln!("{component}: {message}");
    #[cfg(not(debug_assertions))]
    let _ = (component, message);
}
