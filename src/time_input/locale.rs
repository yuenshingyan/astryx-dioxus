use dioxus::prelude::*;

use super::typed_time::{Time, TimeInputHourFormat};

// Hour cycle, digits, localized time templates, and accepted day-period names.
type BrowserClock = (bool, Vec<String>, Vec<String>, Vec<(String, bool)>);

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
                let eval = document::eval(include_str!("locale.js"));
                let _ = eval.send(&locale);
                spawn(async move {
                    if let Ok(result) = eval.join::<BrowserClock>().await {
                        data.set(Some((locale, result)));
                    }
                });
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
        if let Some(text) = self.with_data(|(_, digits, templates, _)| {
            let index = usize::from(is_twelve_hour) * 4
                + usize::from(has_seconds) * 2
                + usize::from(hour >= 12);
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
        self.with_data(|(_, digits, templates, periods)| {
            let mut text = text.to_lowercase();
            for (index, digit) in digits.iter().enumerate() {
                text = text.replace(digit, &index.to_string());
            }
            // The browser templates provide the separator and any surrounding literals.
            for template in templates {
                if let Some((_, tail)) = template.split_once('{')
                    && let Some((separator, _)) = tail.split_once('|')
                    && !separator.is_empty()
                    && separator != ":"
                {
                    text = text.replace(separator, ":");
                }
            }
            let mut period = "";
            for (word, is_pm) in periods {
                if let Some(rest) = text
                    .trim()
                    .strip_prefix(word)
                    .or_else(|| text.trim().strip_suffix(word))
                {
                    text = rest.trim().to_owned();
                    period = if *is_pm { " pm" } else { " am" };
                    break;
                }
            }
            text.push_str(period);
            text
        })
        .unwrap_or_else(|| text.to_owned())
    }

    fn with_data<R>(&self, callback: impl FnOnce(&BrowserClock) -> R) -> Option<R> {
        let data = self.data.read();
        let (_, data) = data.as_ref().filter(|(locale, _)| *locale == self.locale)?;
        Some(callback(data))
    }
}
