use std::cell::RefCell;
use std::collections::HashSet;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::Intl::{
    DateTimeFormat, DateTimeFormatOptions, DateTimeFormatPart, DateTimeFormatPartType, DayFormat,
    HourCycle, MonthFormat, NumericFormat, RelativeTimeFormat, RelativeTimeFormatNumeric,
    RelativeTimeFormatOptions, RelativeTimeFormatStyle, TimeZoneNameFormat, WeekdayFormat,
    YearFormat,
};
use web_sys::js_sys::{Array, Date};

use super::super::component::{TimestampFormat, TimestampTooltipEntry, TimestampTooltipFormat};
use super::super::timestamp_hover_card::TooltipRow;
use super::{BrowserConfig, Display};

#[wasm_bindgen]
extern "C" {
    // DateTimeFormat supports both function and constructor calls. Catch RangeError
    // so malformed locales and unknown zones can use the same fallbacks as before.
    #[wasm_bindgen(js_namespace = Intl, js_name = DateTimeFormat, catch)]
    fn date_time_format(
        locale: &str,
        options: &DateTimeFormatOptions,
    ) -> Result<DateTimeFormat, JsValue>;

    #[wasm_bindgen(js_namespace = console, js_name = warn)]
    fn warn(message: &str);
}

thread_local! {
    static WARNED_ZONES: RefCell<HashSet<String>> = RefCell::default();
}

const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_HOUR: i64 = 3600;
const SECONDS_PER_DAY: i64 = 86_400;
const SECONDS_PER_MONTH: i64 = 2_592_000;
const SECONDS_PER_YEAR: i64 = 31_536_000;

pub(super) struct Formatter<'a> {
    date: Date,
    locale: &'a str,
    zone: Option<&'a str>,
}

struct Trigger {
    name: &'static str,
    text: String,
    accessible: Option<String>,
    delay_ms: Option<i32>,
}

impl<'a> Formatter<'a> {
    pub(super) fn new(config: &'a BrowserConfig) -> Self {
        let locale = config.locale.as_str();
        let locale = if !locale.is_empty()
            && date_time_format(locale, &DateTimeFormatOptions::new()).is_ok()
        {
            locale
        } else {
            "en-US"
        };
        Self {
            date: Date::new(&JsValue::from_f64(config.instant.milliseconds() as f64)),
            locale,
            zone: resolve_zone(config.timezone_id.as_deref()),
        }
    }

    pub(super) fn update(&self, config: &BrowserConfig) -> Option<(Display, Option<i32>)> {
        let Trigger {
            name,
            text,
            accessible,
            delay_ms,
        } = self.trigger(config)?;
        let rows = if !config.has_tooltip {
            Vec::new()
        } else if !config.entries.is_empty() {
            self.entries(&config.entries)?
        } else if accessible.is_some() {
            vec![(
                None,
                self.zone_label(None)?,
                self.format(TimestampTooltipFormat::Full, None, None)?,
                true,
            )]
        } else {
            Vec::new()
        };
        Some(((name, text, accessible, rows), delay_ms))
    }

    fn trigger(&self, config: &BrowserConfig) -> Option<Trigger> {
        // Even a live absolute format never samples the wall clock.
        let format = if let Some(absolute) = config.format.absolute() {
            absolute
        } else {
            let seconds = (Date::now() - config.instant.milliseconds() as f64) / 1000.0;
            // Math.round differs from Rust round at negative half-second ties.
            let diff = (seconds + 0.5).floor() as i64;
            let age = diff.abs();
            if config.format != TimestampFormat::Auto || age <= config.auto_threshold {
                let is_short = config.format == TimestampFormat::RelativeShort;
                let accessible = self.format(
                    TimestampTooltipFormat::Full,
                    None,
                    Some(TimeZoneNameFormat::Long),
                )?;
                return Some(Trigger {
                    name: if is_short {
                        "relative_short"
                    } else {
                        "relative"
                    },
                    text: format_relative(diff, self.locale, is_short),
                    accessible: Some(accessible),
                    delay_ms: config.is_live.then(|| refresh_delay(age)),
                });
            }
            TimestampTooltipFormat::DateTime
        };
        let zone_name = config
            .is_timezone_shown
            .then_some(TimeZoneNameFormat::Short);
        Some(Trigger {
            name: format.as_str(),
            text: self.format(format, self.zone, zone_name)?,
            accessible: None,
            delay_ms: None,
        })
    }

    fn entries(&self, entries: &[TimestampTooltipEntry]) -> Option<Vec<TooltipRow>> {
        let zones: Vec<_> = entries
            .iter()
            .map(|entry| match entry.timezone_id.as_deref() {
                None => self.zone,
                explicit => resolve_zone(explicit),
            })
            .collect();
        let is_multi_zone = zones
            .iter()
            .map(|zone| zone.map(str::to_ascii_lowercase))
            .collect::<HashSet<_>>()
            .len()
            > 1;
        entries
            .iter()
            .zip(zones)
            .map(|(entry, zone)| {
                let long_zone = self.zone_label(zone)?;
                let label = entry
                    .label
                    .as_ref()
                    .filter(|label| !label.is_empty())
                    .cloned()
                    .or_else(|| is_multi_zone.then(|| long_zone.clone()));
                // Even a single viewer-zone row can differ from a pinned trigger.
                let zone_name = (is_multi_zone || self.zone.is_some() || zone.is_some())
                    .then_some(TimeZoneNameFormat::Short);
                let text = self.format(entry.format, zone, zone_name)?;
                Some((label, long_zone, text, entry.is_copyable))
            })
            .collect()
    }

    fn format(
        &self,
        format: TimestampTooltipFormat,
        zone: Option<&str>,
        zone_name: Option<TimeZoneNameFormat>,
    ) -> Option<String> {
        match format {
            TimestampTooltipFormat::UnixSeconds => {
                return Some(((self.date.get_time() / 1000.0).floor() as i64).to_string());
            }
            TimestampTooltipFormat::SystemDate
            | TimestampTooltipFormat::SystemDateTime
            | TimestampTooltipFormat::SystemTime => return self.format_system(format, zone),
            _ => {}
        }
        let options = zone_options(zone);
        options.set_calendar("gregory");
        if format != TimestampTooltipFormat::Time {
            options.set_year(YearFormat::Numeric);
            options.set_month(match format {
                TimestampTooltipFormat::DateLong | TimestampTooltipFormat::Full => {
                    MonthFormat::Long
                }
                _ => MonthFormat::Short,
            });
            options.set_day(DayFormat::Numeric);
        }
        match format {
            TimestampTooltipFormat::DateWeekday => options.set_weekday(WeekdayFormat::Short),
            TimestampTooltipFormat::DateTime
            | TimestampTooltipFormat::Time
            | TimestampTooltipFormat::Full => {
                options.set_hour(NumericFormat::Numeric);
                options.set_minute(NumericFormat::TwoDigit);
                if format == TimestampTooltipFormat::Full {
                    options.set_second(NumericFormat::TwoDigit);
                    options.set_time_zone_name(zone_name.unwrap_or(TimeZoneNameFormat::Short));
                } else if let Some(zone_name) = zone_name {
                    options.set_time_zone_name(zone_name);
                }
            }
            _ => {}
        }
        date_time_format(self.locale, &options)
            .ok()?
            .format()
            .call1(&JsValue::UNDEFINED, self.date.as_ref())
            .ok()?
            .as_string()
    }

    fn zone_label(&self, zone: Option<&str>) -> Option<String> {
        let options = zone_options(zone);
        options.set_time_zone_name(TimeZoneNameFormat::Long);
        let parts = date_time_format(self.locale, &options)
            .ok()?
            .format_to_parts(&self.date);
        Some(find_part(&parts, DateTimeFormatPartType::TimeZoneName).unwrap_or_default())
    }

    fn format_system(&self, format: TimestampTooltipFormat, zone: Option<&str>) -> Option<String> {
        let (date, time) = if let Some(zone) = zone {
            let options = zone_options(Some(zone));
            options.set_calendar("gregory");
            options.set_numbering_system("latn");
            options.set_year(YearFormat::Numeric);
            options.set_month(MonthFormat::TwoDigit);
            options.set_day(DayFormat::TwoDigit);
            options.set_hour(NumericFormat::TwoDigit);
            options.set_minute(NumericFormat::TwoDigit);
            options.set_second(NumericFormat::TwoDigit);
            // h23 avoids rendering local midnight as 24:00 on en-US engines.
            options.set_hour_cycle(HourCycle::H23);
            let parts = date_time_format("en-US", &options)
                .ok()?
                .format_to_parts(&self.date);
            let [year, month, day, hour, minute, second] = [
                DateTimeFormatPartType::Year,
                DateTimeFormatPartType::Month,
                DateTimeFormatPartType::Day,
                DateTimeFormatPartType::Hour,
                DateTimeFormatPartType::Minute,
                DateTimeFormatPartType::Second,
            ]
            .map(|part| find_part(&parts, part));
            (
                format!("{:0>4}-{:0>2}-{:0>2}", year?, month?, day?),
                format!("{:0>2}:{:0>2}:{:0>2}", hour?, minute?, second?),
            )
        } else {
            let date = &self.date;
            (
                format!(
                    "{:04}-{:02}-{:02}",
                    date.get_full_year(),
                    date.get_month() + 1,
                    date.get_date()
                ),
                format!(
                    "{:02}:{:02}:{:02}",
                    date.get_hours(),
                    date.get_minutes(),
                    date.get_seconds()
                ),
            )
        };
        Some(match format {
            TimestampTooltipFormat::SystemDate => date,
            TimestampTooltipFormat::SystemTime => time,
            _ => format!("{date} {time}"),
        })
    }
}

fn zone_options(zone: Option<&str>) -> DateTimeFormatOptions {
    let options = DateTimeFormatOptions::new();
    if let Some(zone) = zone {
        options.set_time_zone(zone);
    }
    options
}

fn resolve_zone(zone: Option<&str>) -> Option<&str> {
    let zone = zone.filter(|zone| !zone.eq_ignore_ascii_case("local"))?;
    if date_time_format("en-US", &zone_options(Some(zone))).is_ok() {
        return Some(zone);
    }
    if WARNED_ZONES.with(|zones| zones.borrow_mut().insert(zone.to_owned())) {
        warn("[Timestamp] Unknown time zone; falling back to the viewer zone.");
    }
    None
}

fn find_part(parts: &Array, kind: DateTimeFormatPartType) -> Option<String> {
    parts.iter().find_map(|part| {
        let part: DateTimeFormatPart = part.unchecked_into();
        (part.type_() == kind).then(|| String::from(part.value()))
    })
}

fn format_relative(diff: i64, locale: &str, is_short: bool) -> String {
    let age = diff.abs();
    let (unit, value, numeric) = if age < 10 || (diff < 0 && age <= 30) {
        ("second", 0, RelativeTimeFormatNumeric::Auto)
    } else {
        let (unit, seconds) = match age {
            ..SECONDS_PER_MINUTE => ("second", 1),
            SECONDS_PER_MINUTE..SECONDS_PER_HOUR => ("minute", SECONDS_PER_MINUTE),
            SECONDS_PER_HOUR..SECONDS_PER_DAY => ("hour", SECONDS_PER_HOUR),
            SECONDS_PER_DAY..SECONDS_PER_MONTH => ("day", SECONDS_PER_DAY),
            SECONDS_PER_MONTH..SECONDS_PER_YEAR => ("month", SECONDS_PER_MONTH),
            _ => ("year", SECONDS_PER_YEAR),
        };
        let value = age / seconds * if diff < 0 { 1 } else { -1 };
        let numeric = if !is_short && seconds == SECONDS_PER_DAY && value == -1 {
            RelativeTimeFormatNumeric::Auto
        } else {
            RelativeTimeFormatNumeric::Always
        };
        (unit, value, numeric)
    };
    let options = RelativeTimeFormatOptions::new();
    options.set_style(if is_short {
        RelativeTimeFormatStyle::Narrow
    } else {
        RelativeTimeFormatStyle::Long
    });
    options.set_numeric(numeric);
    let locales = Array::of1(&JsValue::from_str(locale));
    String::from(RelativeTimeFormat::new(&locales, options.as_ref()).format(value as f64, unit))
}

fn refresh_delay(age: i64) -> i32 {
    match age {
        ..SECONDS_PER_MINUTE => 1000,
        SECONDS_PER_MINUTE..SECONDS_PER_HOUR => 30_000,
        SECONDS_PER_HOUR..SECONDS_PER_DAY => 60_000,
        _ => 300_000,
    }
}
