// Adapted from Astryx hooks/useTreeFocus.ts. See THIRD_PARTY_NOTICES.md.
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
use web_sys::Window;
use web_sys::js_sys::{Date, Reflect};

use crate::utils::typeahead_match::{find_match, next_buffer};

const RESET_MS: f64 = 500.0;

#[wasm_bindgen]
extern "C" {
    type Performance;

    #[wasm_bindgen(method, structural)]
    fn now(this: &Performance) -> f64;
}

#[derive(Default)]
pub(crate) struct TreeTypeahead {
    buffer: Option<(String, f64)>,
}

impl TreeTypeahead {
    pub(crate) fn query(&mut self, view: &Window, key: &str) -> Option<String> {
        if key.encode_utf16().count() != 1 {
            return None;
        }
        let now = Reflect::get(view.as_ref(), &"performance".into())
            .ok()
            .filter(|performance| performance.is_object())
            .map_or_else(Date::now, |performance| {
                performance.unchecked_into::<Performance>().now()
            });
        let previous = self
            .buffer
            .as_ref()
            .filter(|(_, last_key)| now - last_key < RESET_MS)
            .map_or("", |(buffer, _)| buffer.as_str());
        let query = next_buffer(previous, key)?;
        self.buffer = Some((query.clone(), now));
        Some(query)
    }

    pub(crate) fn find<'a, T>(
        items: &'a [T],
        query: &str,
        current: Option<usize>,
        is_disabled: impl Fn(&T) -> bool,
        label: impl Fn(&T) -> String,
    ) -> Option<&'a T> {
        let start = current.map_or(0, |index| {
            index + usize::from(query.encode_utf16().count() == 1)
        });
        let ordered = items[start..]
            .iter()
            .chain(&items[..start])
            .filter(|item| !is_disabled(item))
            .collect::<Vec<_>>();
        find_match(ordered.into_iter(), |item| label(item), query)
    }
}
