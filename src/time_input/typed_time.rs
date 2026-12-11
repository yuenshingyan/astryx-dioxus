/// Fixed hour format for the closed field. When omitted, uses the locale's cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeInputHourFormat {
    TwelveHour,
    TwentyFourHour,
}

/// Reason a typed draft was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeInputEntryErrorKind {
    Unreadable,
    OutOfRange,
}

/// A rejected draft and, when readable, the ISO time it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeInputEntryError {
    pub kind: TimeInputEntryErrorKind,
    pub text: String,
    pub value: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Time(pub(super) u32);

impl Time {
    pub(super) fn iso(text: &str) -> Option<Self> {
        let mut parts = text.split(':');
        let hour = parts.next().filter(|s| s.len() == 2).and_then(number)?;
        let minute = parts.next().filter(|s| s.len() == 2).and_then(number)?;
        let second = match parts.next() {
            Some(s) if s.len() == 2 => number(s)?,
            Some(_) => return None,
            None => 0,
        };
        if parts.next().is_some() {
            return None;
        }
        Self::from_parts(hour, minute, second)
    }

    fn from_parts(hour: u32, minute: u32, second: u32) -> Option<Self> {
        (hour < 24 && minute < 60 && second < 60).then(|| Self(hour * 3600 + minute * 60 + second))
    }

    pub(super) fn parts(self) -> (u32, u32, u32) {
        (self.0 / 3600, self.0 / 60 % 60, self.0 % 60)
    }

    pub(super) fn format(self, has_seconds: bool) -> String {
        let (hour, minute, second) = self.parts();
        if has_seconds {
            format!("{hour:02}:{minute:02}:{second:02}")
        } else {
            format!("{hour:02}:{minute:02}")
        }
    }

    pub(super) fn with_precision(self, has_seconds: bool) -> Self {
        if has_seconds {
            self
        } else {
            Self(self.0 / 60 * 60)
        }
    }

    pub(super) fn shift(self, minutes: f64) -> Option<Self> {
        if !minutes.is_finite() || minutes.fract() != 0.0 || minutes == 0.0 {
            return None;
        }
        let offset = (minutes % 1440.0) as i32 * 60;
        Some(Self((self.0 as i32 + offset).rem_euclid(86400) as u32))
    }

    pub(super) fn is_in_range(self, min: Option<Self>, max: Option<Self>) -> bool {
        match (min, max) {
            // Preserve the native control's existing overnight-range contract.
            (Some(min), Some(max)) if min.0 > max.0 => self.0 >= min.0 || self.0 <= max.0,
            _ => min.is_none_or(|min| self.0 >= min.0) && max.is_none_or(|max| self.0 <= max.0),
        }
    }
}

fn number(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

pub(super) struct DraftReading {
    pub(super) result: Result<Option<String>, TimeInputEntryError>,
    pub(super) is_complete: bool,
}

pub(super) fn read_draft(
    original: &str,
    normalized: &str,
    is_twelve_hour: bool,
    has_seconds: bool,
    min: Option<Time>,
    max: Option<Time>,
) -> DraftReading {
    if original.trim().is_empty() {
        return DraftReading {
            result: Ok(None),
            is_complete: false,
        };
    }
    let Some((time, is_complete)) = parse(normalized, is_twelve_hour, has_seconds) else {
        return DraftReading {
            result: Err(TimeInputEntryError {
                kind: TimeInputEntryErrorKind::Unreadable,
                text: original.to_owned(),
                value: None,
            }),
            is_complete: false,
        };
    };
    // Compare the same precision that the field will emit, not discarded seconds.
    let time = time.with_precision(has_seconds);
    let value = time.format(has_seconds);
    DraftReading {
        result: if time.is_in_range(min, max) {
            Ok(Some(value))
        } else {
            Err(TimeInputEntryError {
                kind: TimeInputEntryErrorKind::OutOfRange,
                text: original.to_owned(),
                value: Some(value),
            })
        },
        is_complete,
    }
}

fn parse(text: &str, is_twelve_hour: bool, has_seconds: bool) -> Option<(Time, bool)> {
    let text = text.trim().to_lowercase();
    let (clock, period) = [
        "p.m.", "p.m", "pm.", "pm", "p.", "p", "a.m.", "a.m", "am.", "am", "a.", "a",
    ]
    .into_iter()
    .find_map(|suffix| {
        text.strip_suffix(suffix)
            .map(|clock| (clock.trim_end(), Some(suffix.starts_with('p'))))
    })
    .unwrap_or((&text, None));
    let (hour, minute, second) = if clock.contains(':') {
        let mut parts = clock.split(':').map(str::trim);
        let hour = parts.next()?;
        let minute = parts.next()?;
        let second = parts.next();
        if parts.next().is_some()
            || hour.len() > 2
            || minute.len() > 2
            || second.is_some_and(|s| s.len() > 2)
        {
            return None;
        }
        (hour, Some(minute), second)
    } else if clock.bytes().all(|b| b.is_ascii_digit()) {
        match clock.len() {
            1 | 2 => (clock, None, None),
            4 => (&clock[..2], Some(&clock[2..]), None),
            6 => (&clock[..2], Some(&clock[2..4]), Some(&clock[4..])),
            _ => return None,
        }
    } else {
        return None;
    };
    let hour = number(hour)?;
    let is_complete = minute.is_some_and(|s| s.len() == 2)
        && (!has_seconds || second.is_some_and(|s| s.len() == 2))
        && (!is_twelve_hour || period.is_some() || hour == 0 || (13..=23).contains(&hour));
    let minute = match minute {
        Some(s) => number(s)?,
        None => 0,
    };
    let second = match second {
        Some(s) => number(s)?,
        None => 0,
    };
    let hour = match period {
        Some(is_pm) if (1..=12).contains(&hour) => hour % 12 + if is_pm { 12 } else { 0 },
        Some(_) => return None,
        None => hour,
    };
    Some((Time::from_parts(hour, minute, second)?, is_complete))
}

#[cfg(test)]
mod tests {
    use super::{Time, TimeInputEntryErrorKind, read_draft};

    #[test]
    fn completeness_uses_a_period_or_an_unambiguous_hour_in_a_twelve_hour_field() {
        for (text, is_complete) in [
            ("8:30", false),
            ("8:30 PM", true),
            ("00:30", true),
            ("20:30", true),
            ("20:3", false),
            ("noon-ish", false),
        ] {
            let draft = read_draft(text, text, true, false, Time::iso("23:00"), None);
            assert_eq!(draft.is_complete, is_complete, "{text}");
            let error = draft
                .result
                .expect_err("all drafts in this case are rejected");
            let expected = if text == "noon-ish" {
                TimeInputEntryErrorKind::Unreadable
            } else {
                TimeInputEntryErrorKind::OutOfRange
            };
            assert_eq!(error.kind, expected, "{text}");
            assert_eq!(error.text, text);
        }
    }

    #[test]
    fn twelve_hour_completeness_covers_every_hour_and_seconds_precision() {
        for hour in 0..24 {
            for has_seconds in [false, true] {
                let text = if has_seconds {
                    format!("{hour:02}:30:15")
                } else {
                    format!("{hour:02}:30")
                };
                let draft = read_draft(&text, &text, true, has_seconds, Time::iso("23:59"), None);
                assert_eq!(draft.is_complete, hour == 0 || hour >= 13, "{text}");
                let error = draft.result.expect_err("all times are before the bound");
                assert_eq!(error.kind, TimeInputEntryErrorKind::OutOfRange);
                assert_eq!(error.text, text);
                assert_eq!(error.value.as_deref(), Some(text.as_str()));
            }
        }
        for text in ["8:30 AM", "8:30 PM", "12:30 AM", "12:30 PM"] {
            assert!(read_draft(text, text, true, false, None, None).is_complete);
            assert!(!read_draft(text, text, true, true, None, None).is_complete);
        }
        let unreadable = read_draft("25:00", "25:00", true, false, None, None);
        assert!(!unreadable.is_complete);
        let error = unreadable.result.expect_err("hour 25 is unreadable");
        assert_eq!(error.kind, TimeInputEntryErrorKind::Unreadable);
        assert_eq!(error.value, None);
        assert_eq!(
            read_draft("  ", "  ", true, false, None, None).result,
            Ok(None)
        );
    }

    #[test]
    fn bounds_compare_at_the_precision_emitted_to_the_caller() {
        let text = "09:00:45";
        let min = Time::iso("09:00:30");
        let minute = read_draft(text, text, false, false, min, None);
        let error = minute.result.expect_err("09:00 is below 09:00:30");
        assert_eq!(error.kind, TimeInputEntryErrorKind::OutOfRange);
        assert_eq!(error.value.as_deref(), Some("09:00"));
        let second = read_draft(text, text, false, true, min, None);
        assert_eq!(second.result, Ok(Some("09:00:45".to_owned())));
    }

    #[test]
    fn integer_steps_wrap_and_preserve_seconds() {
        let time = Time::iso("23:55:45").expect("valid ISO time");
        assert_eq!(
            time.shift(15.0).map(|t| t.format(true)).as_deref(),
            Some("00:10:45")
        );
        assert!(time.shift(1.5).is_none());
    }
}
