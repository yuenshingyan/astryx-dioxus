//! Composition-key detection from Meta Astryx `utils/ime.ts`.
//! Source pin: 476a3153417dbf75c565f7df05b0784e94ddd59e.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;
#[cfg(target_arch = "wasm32")]
use web_sys::Event;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Reflect;

const IME_PROCESSING_KEY_CODE: f64 = 229.0;

fn is_processing(is_composing: Option<bool>, key_code: Option<f64>) -> bool {
    is_composing == Some(true) || key_code == Some(IME_PROCESSING_KEY_CODE)
}

/// Do not interpret Enter, Escape, or arrows as commands during composition.
/// Some IMEs report key code 229 before `isComposing` becomes true.
#[cfg(target_arch = "wasm32")]
pub(crate) fn is_ime_key_event(event: &Event) -> bool {
    let is_composing = Reflect::get(event.as_ref(), &JsValue::from_str("isComposing"))
        .ok()
        .and_then(|value| value.as_bool());
    if is_composing == Some(true) {
        return true;
    }
    let key_code = Reflect::get(event.as_ref(), &JsValue::from_str("keyCode"))
        .ok()
        .and_then(|value| value.as_f64());
    is_processing(is_composing, key_code)
}

#[cfg(test)]
mod tests {
    use super::is_processing;

    #[test]
    fn standard_and_legacy_composition_signals_block_commands() {
        assert!(is_processing(Some(true), None));
        assert!(is_processing(Some(true), Some(13.0)));
        assert!(is_processing(Some(false), Some(229.0)));
        assert!(is_processing(None, Some(229.0)));
    }

    #[test]
    fn ordinary_or_missing_key_data_does_not_block_commands() {
        assert!(!is_processing(Some(false), Some(13.0)));
        assert!(!is_processing(Some(false), Some(27.0)));
        assert!(!is_processing(None, None));
        assert!(!is_processing(Some(false), Some(f64::NAN)));
    }
}
