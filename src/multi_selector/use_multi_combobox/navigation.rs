use dioxus::prelude::*;

use crate::SelectorChoice;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Highlight {
    #[default]
    None,
    Option(usize),
    Action(usize),
}

impl Highlight {
    pub(super) fn index(self) -> Option<usize> {
        match self {
            Self::None => None,
            Self::Option(index) | Self::Action(index) => Some(index),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct HighlightState {
    highlight: Highlight,
    should_scroll: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Navigation(Signal<HighlightState>);

impl Navigation {
    pub(super) fn new() -> Self {
        Self(use_signal(HighlightState::default))
    }

    pub(super) fn highlight(self) -> Highlight {
        self.0.read().highlight
    }

    pub(super) fn peek(self) -> Highlight {
        self.0.peek().highlight
    }

    pub(super) fn should_scroll(self) -> bool {
        self.0.read().should_scroll
    }

    pub(super) fn set_index(self, index: Option<usize>) {
        self.select(index.map_or(Highlight::None, Highlight::Option));
    }

    pub(super) fn select(self, highlight: Highlight) {
        self.set(highlight, highlight != Highlight::None);
    }

    pub(super) fn hover(self, highlight: Highlight) {
        self.set(highlight, false);
    }

    fn set(mut self, highlight: Highlight, should_scroll: bool) {
        let next = HighlightState {
            highlight,
            should_scroll,
        };
        if *self.0.peek() != next {
            self.0.set(next);
        }
    }
}

pub(super) fn enabled_index(
    items: &[SelectorChoice],
    current: Option<usize>,
    from_end: bool,
) -> Option<usize> {
    let mut enabled = items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| (!item.is_disabled).then_some(i));
    match (current, from_end) {
        (None, false) => enabled.next(),
        (None, true) => enabled.next_back(),
        (Some(current), false) => enabled.find(|&index| index > current),
        (Some(current), true) => enabled.rfind(|&index| index < current),
    }
}

const TYPEAHEAD_RESET_MS: f64 = 750.0;

#[derive(Default)]
pub(super) struct Typeahead {
    prefix: String,
    last_key_ms: f64,
}

impl Typeahead {
    pub(super) fn find(
        &mut self,
        items: &[SelectorChoice],
        current: Option<usize>,
        key: &str,
        now_ms: f64,
    ) -> Option<usize> {
        // Expire lazily; there is no pending timer to clean up on unmount.
        if now_ms - self.last_key_ms >= TYPEAHEAD_RESET_MS {
            self.prefix.clear();
        }
        self.last_key_ms = now_ms;
        let key = key.to_lowercase();
        if self.prefix == key {
            self.prefix.clear();
        }
        self.prefix.push_str(&key);
        let start = current.map_or(0, |index| index + usize::from(self.prefix == key));
        (0..items.len())
            .map(|offset| (start + offset) % items.len())
            .find(|&index| {
                let item = &items[index];
                !item.is_disabled && item.label.trim().to_lowercase().starts_with(&self.prefix)
            })
    }
}

#[cfg(test)]
mod tests {
    use crate::SelectorChoice;

    use super::{Typeahead, enabled_index};

    fn choices() -> Vec<SelectorChoice> {
        ["Disabled", "Apple", "Apricot", "Banana"]
            .into_iter()
            .enumerate()
            .map(|(index, label)| SelectorChoice {
                value: label.into(),
                label: label.into(),
                is_disabled: index == 0,
            })
            .collect()
    }

    #[test]
    fn navigation_skips_disabled_edges_and_stops_at_ends() {
        let items = choices();
        assert_eq!(enabled_index(&items, None, false), Some(1));
        assert_eq!(enabled_index(&items, None, true), Some(3));
        assert_eq!(enabled_index(&items, Some(1), true), None);
        assert_eq!(enabled_index(&items, Some(3), false), None);
        assert_eq!(enabled_index(&items, Some(2), true), Some(1));
        assert_eq!(enabled_index(&items, Some(2), false), Some(3));
        assert_eq!(enabled_index(&items[..1], None, false), None);
    }

    #[test]
    fn typeahead_refines_prefix_cycles_and_expires() {
        let items = choices();
        let mut typeahead = Typeahead::default();
        assert_eq!(typeahead.find(&items, Some(1), "A", 0.0), Some(2));
        assert_eq!(typeahead.find(&items, Some(2), "a", 40.0), Some(1));
        assert_eq!(typeahead.find(&items, Some(1), "p", 80.0), Some(1));
        assert_eq!(typeahead.find(&items, Some(1), "r", 120.0), Some(2));
        assert_eq!(typeahead.find(&items, Some(2), "b", 870.0), Some(3));
        assert_eq!(typeahead.find(&items, Some(3), "d", 1640.0), None);
    }
}
