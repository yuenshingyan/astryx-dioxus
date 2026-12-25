use std::cmp::Ordering;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Object, RangeError, Reflect};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Intl, js_name = Collator)]
    type BrowserCollator;

    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = Collator)]
    fn new(locale: &str, options: &Object) -> Result<BrowserCollator, JsValue>;

    #[wasm_bindgen(method, structural, js_name = compare)]
    fn compare_strings(this: &BrowserCollator, left: &str, right: &str) -> i32;
}

#[cfg(target_arch = "wasm32")]
pub(super) struct NumericCollator(BrowserCollator);

#[cfg(target_arch = "wasm32")]
impl NumericCollator {
    pub(super) fn new(locale: &str) -> Self {
        let options = Object::new();
        if let Err(error) = Reflect::set(&options, &JsValue::from_str("numeric"), &JsValue::TRUE) {
            wasm_bindgen::throw_val(error);
        }
        let collator = match BrowserCollator::new(locale, &options) {
            Ok(collator) => collator,
            Err(error) if error.is_instance_of::<RangeError>() => {
                match BrowserCollator::new("en", &options) {
                    Ok(collator) => collator,
                    Err(error) => wasm_bindgen::throw_val(error),
                }
            }
            Err(error) => wasm_bindgen::throw_val(error),
        };
        Self(collator)
    }

    pub(super) fn compare(&self, left: &str, right: &str) -> Ordering {
        self.0.compare_strings(left, right).cmp(&0)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) struct NumericCollator;

#[cfg(not(target_arch = "wasm32"))]
impl NumericCollator {
    pub(super) fn new(_locale: &str) -> Self {
        Self
    }

    // Native builds have no Intl. Compare decimal runs by magnitude without
    // parsing them into a bounded integer; otherwise compare text literally.
    pub(super) fn compare(&self, mut left: &str, mut right: &str) -> Ordering {
        while let (Some(a), Some(b)) = (left.chars().next(), right.chars().next()) {
            if a.is_ascii_digit() && b.is_ascii_digit() {
                let left_tail = left.trim_start_matches(|ch: char| ch.is_ascii_digit());
                let right_tail = right.trim_start_matches(|ch: char| ch.is_ascii_digit());
                let a = left[..left.len() - left_tail.len()].trim_start_matches('0');
                let b = right[..right.len() - right_tail.len()].trim_start_matches('0');
                let order = a.len().cmp(&b.len()).then_with(|| a.cmp(b));
                if order != Ordering::Equal {
                    return order;
                }
                left = left_tail;
                right = right_tail;
            } else if a == b {
                left = &left[a.len_utf8()..];
                right = &right[b.len_utf8()..];
            } else {
                return a.cmp(&b);
            }
        }
        left.len().cmp(&right.len())
    }
}
