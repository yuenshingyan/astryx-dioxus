//! Meta Astryx `utils/touchQueries.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::Window;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Function, Reflect};

/// Matches the primary pointer, independently of other available pointers or hover.
/// Callers that observe changes own the media query in their element's document view.
pub(crate) const TOUCH_QUERY: &str = "(pointer: coarse)";

/// The engine feature query used by the pinned iOS WebKit workarounds.
#[cfg(target_arch = "wasm32")]
const IOS_SUPPORTS_QUERY: &str = "(-webkit-touch-callout: none)";

/// Read the target window's engine feature, without browser-name detection.
#[cfg(target_arch = "wasm32")]
pub(crate) fn is_ios_webkit(view: &Window) -> bool {
    let Ok(css) = Reflect::get(view.as_ref(), &JsValue::from_str("CSS")) else {
        return false;
    };
    let Some(supports) = Reflect::get(&css, &JsValue::from_str("supports"))
        .ok()
        .and_then(|value| value.dyn_into::<Function>().ok())
    else {
        return false;
    };
    supports
        .call1(&css, &JsValue::from_str(IOS_SUPPORTS_QUERY))
        .is_ok_and(|result| result.as_bool() == Some(true))
}
