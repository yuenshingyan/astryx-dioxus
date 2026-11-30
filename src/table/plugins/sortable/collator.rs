use std::cmp::Ordering;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/table/plugins/sortable/collator.js")]
extern "C" {
    pub(super) type NumericCollator;

    #[wasm_bindgen(constructor)]
    pub(super) fn new(locale: &str) -> NumericCollator;

    #[wasm_bindgen(method, js_name = compare)]
    fn compare_strings(this: &NumericCollator, left: &str, right: &str) -> i32;
}

#[cfg(target_arch = "wasm32")]
impl NumericCollator {
    pub(super) fn compare(&self, left: &str, right: &str) -> Ordering {
        self.compare_strings(left, right).cmp(&0)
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
