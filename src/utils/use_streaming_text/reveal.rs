#[path = "boundaries.rs"]
mod boundaries;

use boundaries::{LetterOrNumber, next_boundary};

#[derive(Default)]
pub(super) struct Reveal {
    source: Vec<u16>,
    cursor: usize,
    published: String,
    boundary: Option<usize>,
    cadence: Option<f64>,
    is_fast: bool,
    last_tick: Option<f64>,
    credit: usize,
}

pub(super) struct Update {
    pub(super) should_cancel_frame: bool,
    pub(super) published: Option<String>,
}

impl Reveal {
    pub(super) fn update(
        &mut self,
        source: &str,
        cadence: Option<f64>,
        is_fast: bool,
        classify: LetterOrNumber,
    ) -> Update {
        let next: Vec<_> = source.encode_utf16().collect();
        let is_replacement = !next.starts_with(&self.source);
        if is_replacement {
            self.cursor = 0;
            self.boundary = None;
        }
        let should_cancel_frame =
            is_replacement || self.cadence != cadence || self.is_fast != is_fast;
        if should_cancel_frame {
            self.reset_clock();
        }
        self.source = next;
        self.cadence = cadence;
        self.is_fast = is_fast;
        if cadence.is_none() {
            self.cursor = self.source.len();
            self.boundary = None;
        } else if self.boundary.is_none() {
            self.boundary = next_boundary(&self.source, self.cursor, classify);
        }
        Update {
            should_cancel_frame,
            published: self.publish(),
        }
    }

    pub(super) fn has_pending_boundary(&self) -> bool {
        self.boundary.is_some()
    }

    pub(super) fn tick(&mut self, now: f64, classify: LetterOrNumber) -> Option<String> {
        let cadence = self.cadence?;
        let is_eligible = self.last_tick.is_none_or(|last| now - last >= cadence);
        if !self.has_pending_boundary() || !is_eligible {
            return None;
        }
        self.last_tick = Some(now);
        let backlog = self.source.len() - self.cursor;
        self.credit += if self.is_fast {
            4 + (backlog / 80).min(12)
        } else {
            2
        };
        let before = self.cursor;
        while let Some(end) = self
            .boundary
            .filter(|&end| end - self.cursor <= self.credit)
        {
            self.credit -= end - self.cursor;
            self.cursor = end;
            self.boundary = next_boundary(&self.source, end, classify);
        }
        if !self.has_pending_boundary() {
            self.reset_clock();
        }
        if before == self.cursor {
            return None;
        }
        self.publish()
    }

    fn reset_clock(&mut self) {
        self.last_tick = None;
        self.credit = 0;
    }

    fn publish(&mut self) -> Option<String> {
        let prefix = &self.source[..self.cursor];
        if prefix.iter().copied().eq(self.published.encode_utf16()) {
            return None;
        }
        // A boundary ends at whitespace, a fence newline or the end of a
        // complete Rust string, never between halves of a surrogate pair.
        self.published = String::from_utf16_lossy(prefix);
        Some(self.published.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::Reveal;

    fn classify(unit: u16) -> bool {
        // The state fixtures don't exercise the intraword Unicode category
        // distinction. The exact classifier is supplied by the browser adapter.
        u8::try_from(unit).is_ok_and(|unit| unit.is_ascii_alphanumeric())
    }

    #[test]
    fn frame_budgets_are_utf16_and_timestamp_gated_without_late_frame_catchup() {
        for (words, cadence, is_fast, budget) in [
            (1000, 50.0, false, 2),
            (10, 8.0, true, 4),
            (100, 8.0, true, 6),
            (1000, 8.0, true, 16),
        ] {
            let mut reveal = Reveal::default();
            let source = "a ".repeat(words);
            assert_eq!(
                reveal
                    .update(&source, Some(cadence), is_fast, classify)
                    .published,
                None
            );
            assert!(reveal.has_pending_boundary());
            assert_eq!(reveal.tick(0.0, classify), Some("a ".repeat(budget / 2)));
            assert_eq!(reveal.tick(cadence - 1.0, classify), None);
            assert_eq!(reveal.tick(10_000.0, classify), Some("a ".repeat(budget)));
        }

        let mut reveal = Reveal::default();
        reveal.update("😀 a ", Some(50.0), false, classify);
        assert_eq!(reveal.tick(0.0, classify), None);
        assert_eq!(reveal.tick(50.0, classify).as_deref(), Some("😀 "));
        assert_eq!(reveal.tick(100.0, classify).as_deref(), Some("😀 a "));
    }

    #[test]
    fn incomplete_bursts_keep_markdown_atomic_and_pause_without_banking_credit() {
        let mut reveal = Reveal::default();
        let mut target = String::from("prefix ");
        reveal.update(&target, Some(50.0), false, classify);
        for time in [0.0, 50.0, 100.0] {
            assert_eq!(reveal.tick(time, classify), None);
        }
        assert_eq!(reveal.tick(150.0, classify).as_deref(), Some("prefix "));
        assert!(!reveal.has_pending_boundary());

        let mut time = 150.0;
        for (incomplete, suffix) in [
            ("**two", " words** "),
            ("[nested [label]](url(a)", ")\n"),
            ("```rs\ncode\n```", "\n"),
            ("- [x] 👩‍💻", " "),
            ("cafe\u{0301}", " "),
        ] {
            target.push_str(incomplete);
            let arrival = reveal.update(&target, Some(50.0), false, classify);
            assert!(
                !arrival.should_cancel_frame,
                "an appended burst keeps its clock configuration"
            );
            assert_eq!(arrival.published, None);
            assert!(!reveal.has_pending_boundary(), "{target:?}");

            target.push_str(suffix);
            assert_eq!(
                reveal
                    .update(&target, Some(50.0), false, classify)
                    .published,
                None
            );
            let unit_cost = incomplete.encode_utf16().count() + suffix.encode_utf16().count();
            for frame in 0..unit_cost.div_ceil(2) {
                time += 50.0;
                let published = reveal.tick(time, classify);
                if frame + 1 == unit_cost.div_ceil(2) {
                    assert_eq!(published.as_deref(), Some(target.as_str()));
                } else {
                    assert_eq!(published, None, "partial Markdown must not publish");
                }
            }
            assert!(!reveal.has_pending_boundary());
        }
    }

    #[test]
    fn arrival_pause_resume_completion_and_replacement_keep_the_right_cursor_and_credit() {
        let mut reveal = Reveal::default();
        reveal.update("hel", Some(50.0), false, classify);
        assert!(!reveal.has_pending_boundary());
        reveal.update("hello wor", Some(50.0), false, classify);
        assert_eq!(reveal.tick(10.0, classify), None);
        assert_eq!(reveal.tick(59.0, classify), None);
        assert_eq!(reveal.tick(60.0, classify), None);
        assert_eq!(reveal.tick(109.0, classify), None);
        assert_eq!(reveal.tick(110.0, classify).as_deref(), Some("hello "));
        assert!(!reveal.has_pending_boundary());

        let target = "hello world! **unfinished";
        assert_eq!(
            reveal.update(target, Some(50.0), false, classify).published,
            None
        );
        assert_eq!(reveal.tick(111.0, classify), None);
        let complete = reveal.update(target, None, false, classify);
        assert!(complete.should_cancel_frame);
        assert_eq!(complete.published.as_deref(), Some(target));
        assert!(!reveal.has_pending_boundary());
        assert_eq!(
            reveal
                .update(
                    "hello world! **unfinished again ",
                    Some(50.0),
                    false,
                    classify
                )
                .published,
            None
        );
        assert_eq!(reveal.tick(112.0, classify), None);

        let replacement = reveal.update("new word ", Some(50.0), false, classify);
        assert!(replacement.should_cancel_frame);
        assert_eq!(replacement.published.as_deref(), Some(""));
        assert_eq!(reveal.tick(113.0, classify), None);
        let speed_change = reveal.update("new word ", Some(8.0), true, classify);
        assert!(speed_change.should_cancel_frame);
        assert_eq!(reveal.tick(114.0, classify).as_deref(), Some("new "));
        assert_eq!(reveal.tick(122.0, classify), None);
        assert_eq!(reveal.tick(130.0, classify).as_deref(), Some("new word "));
        assert!(!reveal.has_pending_boundary());
        assert_eq!(
            reveal
                .update("", Some(8.0), true, classify)
                .published
                .as_deref(),
            Some("")
        );
    }
}
