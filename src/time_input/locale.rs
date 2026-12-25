use dioxus::prelude::*;

use super::typed_time::{Time, TimeInputHourFormat};

#[cfg(target_arch = "wasm32")]
mod browser;

// Hour cycle, digits, templates, day periods, numeric separators and edge words.
type BrowserClock = (
    bool,
    Vec<String>,
    Vec<String>,
    Vec<(String, bool)>,
    Vec<String>,
    Vec<String>,
);

#[derive(Clone)]
pub(super) struct LocaleClock {
    locale: String,
    data: Signal<Option<(String, BrowserClock)>>,
}

impl LocaleClock {
    pub(super) fn new(locale: String, is_mounted: bool) -> Self {
        let mut data = use_signal(|| None);
        use_effect(use_reactive(
            (&locale, &is_mounted),
            move |(locale, is_mounted)| {
                if !is_mounted {
                    return;
                }
                if let Some(result) = browser_clock(&locale) {
                    data.set(Some((locale, result)));
                }
            },
        ));
        Self { locale, data }
    }

    pub(super) fn is_twelve_hour(&self, format: Option<TimeInputHourFormat>) -> bool {
        match format {
            Some(TimeInputHourFormat::TwelveHour) => true,
            Some(TimeInputHourFormat::TwentyFourHour) => false,
            None => self.with_data(|data| data.0).unwrap_or_else(|| {
                // The fallback serves SSR; in the browser Intl supplies the locale default.
                let tag = self.locale.to_ascii_lowercase();
                if let Some((_, cycle)) = tag.split_once("-hc-") {
                    return matches!(cycle.split('-').next(), Some("h11" | "h12"));
                }
                matches!(
                    tag.as_str(),
                    "en" | "en-us" | "en-ca" | "en-au" | "en-nz" | "en-ph" | "en-in"
                ) || tag.starts_with("en-us-")
            }),
        }
    }

    pub(super) fn format(&self, time: Time, is_twelve_hour: bool, has_seconds: bool) -> String {
        let (hour, minute, second) = time.parts();
        let display_hour = if is_twelve_hour {
            (hour + 11) % 12 + 1
        } else {
            hour
        };
        let hour_text = if is_twelve_hour {
            display_hour.to_string()
        } else {
            format!("{display_hour:02}")
        };
        if let Some(text) = self.with_data(|(_, digits, templates, ..)| {
            let index = if is_twelve_hour {
                2 + usize::from(has_seconds) * 24 + hour as usize
            } else {
                usize::from(has_seconds)
            };
            let text = templates[index]
                .replace('{', &hour_text)
                .replace('|', &format!("{minute:02}"))
                .replace('}', &format!("{second:02}"));
            text.chars()
                .map(|ch| {
                    if ch.is_ascii_digit() {
                        digits[ch as usize - '0' as usize].clone()
                    } else {
                        ch.to_string()
                    }
                })
                .collect::<String>()
        }) {
            return text;
        }
        let mut text = if has_seconds {
            format!("{hour_text}:{minute:02}:{second:02}")
        } else {
            format!("{hour_text}:{minute:02}")
        };
        if is_twelve_hour {
            text.push_str(if hour < 12 { " AM" } else { " PM" });
        }
        text
    }

    pub(super) fn normalize(&self, text: &str) -> String {
        let text = text
            .chars()
            .filter_map(|ch| match ch {
                '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2066}'..='\u{2069}' | '\u{feff}' => None,
                '\u{00a0}' | '\u{2007}' | '\u{202f}' => Some(' '),
                _ => Some(ch),
            })
            .collect::<String>();
        self.with_data(|(_, digits, _, periods, separators, edges)| {
            let mut folded = text.to_lowercase();
            for (index, digit) in digits.iter().enumerate() {
                folded = folded.replace(digit, &index.to_string());
            }
            normalize_literals(&folded, periods, separators, edges)
        })
        .unwrap_or(text)
    }

    fn with_data<R>(&self, callback: impl FnOnce(&BrowserClock) -> R) -> Option<R> {
        let data = self.data.read();
        let (_, data) = data.as_ref().filter(|(locale, _)| *locale == self.locale)?;
        Some(callback(data))
    }
}

fn browser_clock(locale: &str) -> Option<BrowserClock> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::read_clock(locale).ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = locale;
        None
    }
}

fn normalize_literals(
    text: &str,
    periods: &[(String, bool)],
    separators: &[String],
    edges: &[String],
) -> String {
    let mut clock = text.trim();
    let mut period = None;
    loop {
        if period.is_none()
            && let Some((rest, is_pm)) = periods
                .iter()
                .find_map(|(word, is_pm)| strip_edge(clock, word).map(|rest| (rest, *is_pm)))
        {
            clock = rest;
            period = Some(is_pm);
        } else if let Some(rest) = edges.iter().find_map(|word| strip_edge(clock, word)) {
            clock = rest;
        } else {
            break;
        }
    }

    let mut clock = clock.to_owned();
    for separator in separators {
        let between_digits =
            clock
                .match_indices(separator.as_str())
                .filter_map(|(start, separator)| {
                    let end = start + separator.len();
                    let left = clock[..start].trim_end().as_bytes().last()?;
                    let right = clock[end..].trim_start().as_bytes().first()?;
                    (left.is_ascii_digit() && right.is_ascii_digit()).then_some(start..end)
                });
        let ranges = between_digits.collect::<Vec<_>>();
        for range in ranges.into_iter().rev() {
            clock.replace_range(range, ":");
        }
    }
    if let Some(is_pm) = period {
        clock.push_str(if is_pm { " pm" } else { " am" });
    }
    clock
}

fn strip_edge<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let is_boundary =
        |ch: Option<char>| ch.is_none_or(|ch| ch.is_ascii_digit() || ch.is_whitespace());
    text.strip_prefix(word)
        .filter(|rest| is_boundary(rest.chars().next()))
        .or_else(|| {
            text.strip_suffix(word)
                .filter(|rest| is_boundary(rest.chars().next_back()))
        })
        .map(str::trim)
}

#[cfg(test)]
mod tests {
    use super::normalize_literals;

    #[test]
    fn normalizes_distinct_separators_and_trailing_units() {
        let separators = ["min".to_owned(), "h".to_owned()];
        let edges = ["s".to_owned()];
        assert_eq!(
            normalize_literals("14 h 30 min 05 s", &[], &separators, &edges),
            "14 : 30 : 05"
        );
    }

    #[test]
    fn strips_locale_words_only_at_valid_edges() {
        let periods = [("m".to_owned(), false)];
        let separators = [".".to_owned()];
        let edges = ["kl.".to_owned()];
        assert_eq!(
            normalize_literals("kl. 2.30 m", &periods, &separators, &edges),
            "2:30 am"
        );
        assert_eq!(
            normalize_literals("2.30 pm", &periods, &separators, &edges),
            "2:30 pm"
        );
    }
}
