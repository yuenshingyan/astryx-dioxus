use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::KeyboardEvent as DomKeyboardEvent;

use super::SelectorOptionData;

pub(super) fn step(current: Option<usize>, count: usize, key: &Key) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match key {
        Key::Home => Some(0),
        Key::End => Some(last),
        Key::ArrowDown => Some(current.map_or(0, |index| (index + 1).min(last))),
        Key::ArrowUp => Some(current.map_or(last, |index| index.saturating_sub(1))),
        _ => current,
    }
}

#[derive(Default)]
pub(super) struct Typeahead {
    prefix: String,
    last_key: f64,
}

impl Typeahead {
    pub(super) fn has_prefix(&self, time: f64) -> bool {
        !self.prefix.is_empty() && (0.0..=500.0).contains(&(time - self.last_key))
    }

    pub(super) fn find(
        &mut self,
        text: &str,
        time: f64,
        options: &[SelectorOptionData],
        current: Option<usize>,
    ) -> Option<usize> {
        if !self.has_prefix(time) {
            self.prefix.clear();
        }
        let text = text.to_lowercase();
        let should_cycle = self.prefix == text;
        let is_first = self.prefix.is_empty();
        if !should_cycle {
            self.prefix.push_str(&text);
        }
        self.last_key = time;
        let start = current.map_or(0, |index| index + usize::from(is_first || should_cycle));
        (0..options.len())
            .map(|offset| (start + offset) % options.len())
            .find(|&index| {
                options[index]
                    .label
                    .to_lowercase()
                    .starts_with(&self.prefix)
            })
    }
}

pub(super) fn key_time(event: &KeyboardEvent) -> f64 {
    #[cfg(target_arch = "wasm32")]
    if let Some(event) = event.data().downcast::<DomKeyboardEvent>() {
        return event.time_stamp();
    }
    let _ = event;
    0.0
}
