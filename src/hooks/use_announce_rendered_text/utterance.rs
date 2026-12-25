#[derive(Default)]
pub(super) struct Utterance {
    spoken: Option<(String, String)>,
}

impl Utterance {
    pub(super) fn remember(&mut self, occasion: &str, text: &str) -> bool {
        if text.is_empty()
            || self
                .spoken
                .as_ref()
                .is_some_and(|(last_occasion, last_text)| {
                    last_occasion == occasion && last_text == text
                })
        {
            return false;
        }
        self.spoken = Some((occasion.to_owned(), text.to_owned()));
        true
    }

    pub(super) fn rearm(&mut self) {
        self.spoken = None;
    }
}

#[cfg(test)]
mod tests {
    use super::Utterance;

    #[test]
    fn only_new_text_or_a_new_occasion_updates_the_utterance() {
        let mut utterance = Utterance::default();
        // Page-load and hydration text is remembered even when not queued.
        assert!(utterance.remember("", "Loading"));
        assert!(!utterance.remember("", "Loading"));
        assert!(utterance.remember("", "No results"));
        assert!(utterance.remember("new query", "No results"));
        assert!(!utterance.remember("new query", "No results"));
    }

    #[test]
    fn inactive_roots_rearm_but_empty_text_does_not() {
        let mut utterance = Utterance::default();
        assert!(utterance.remember("", "Saving"));
        assert!(!utterance.remember("", ""));
        assert!(!utterance.remember("", "Saving"));
        utterance.rearm();
        assert!(utterance.remember("", "Saving"));
    }
}
