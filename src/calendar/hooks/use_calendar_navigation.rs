use std::fmt;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use super::use_calendar_days::calendar_year_offset;
use crate::calendar::component::{MONTHS, gregorian_day_index, month_length, parse_date};
use crate::i18n::{InternationalizationProviderProps, use_locale};
use crate::{CalendarSystem, PlainDate};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/utils/use_calendar_navigation.js")]
extern "C" {
    #[wasm_bindgen(catch, js_name = temporalStepMonth)]
    fn temporal_step_month(
        calendar: &str,
        year: i32,
        month: u8,
        day: u8,
        delta: i32,
    ) -> Result<Vec<i32>, JsValue>;
    #[wasm_bindgen(catch, js_name = intlMonthLabel)]
    fn intl_month_label(
        calendar: &str,
        locale: &str,
        year: i32,
        month: u8,
        day: u8,
    ) -> Result<String, JsValue>;
    #[wasm_bindgen(js_name = localToday)]
    fn local_today() -> String;
}

/// Configuration for the headless calendar pager.
#[derive(Clone, Copy, Default)]
pub struct UseCalendarNavigationOptions<'a> {
    /// Initial Gregorian ISO date (`YYYY-MM-DD`); defaults to today.
    pub initial_value: Option<&'a str>,
    /// Gregorian ISO date determining the visible month in controlled mode.
    /// Without a callback, this only seeds the initial focus, taking precedence
    /// over `initial_value`.
    pub focus_date: Option<&'a str>,
    /// Requests a new focus date (the first day of the target calendar month).
    /// With `focus_date`, the caller must accept the request to move the view.
    pub on_focus_date_change: Option<EventHandler<String>>,
    /// Number of consecutive calendar months, either 1 (default) or 2.
    pub number_of_months: CalendarMonthCount,
    /// Explicit calendar identifier; defaults to `gregory`, not the provider's
    /// calendar. `gregory`, `iso8601`, `buddhist`, `roc`, and `japanese` don't
    /// require Temporal. Others (e.g. `persian` and `hebrew`) use Gregorian
    /// months when the host lacks Temporal support for that calendar.
    pub calendar: CalendarSystem<'static>,
}

/// Number of calendar months to show at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarMonthCount {
    /// One month (the default).
    #[default]
    One,
    /// Two consecutive months.
    Two,
}

/// Year and ordinal month in the active calendar, as used by `use_calendar_days`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarYearMonth {
    /// Calendar-relative year.
    pub year: i32,
    /// One-based ordinal month, including leap months where applicable.
    pub month: u8,
}

/// The pager's visible month data and navigation actions. It renders no UI.
#[derive(Clone)]
pub struct CalendarNavigation {
    /// First day of the primary calendar month, expressed in Gregorian fields.
    pub base_month: PlainDate,
    /// First day of each visible calendar month, expressed in Gregorian fields.
    pub visible_months: Vec<PlainDate>,
    /// Year and month pairs in the active calendar matching `visible_months`.
    pub visible_calendar_months: Vec<CalendarYearMonth>,
    /// Stand-alone month/year labels in the provider locale, joined by ` – `.
    /// On native Rust the labels fall back to English month names and numeric years.
    pub month_year_label: String,
    /// Gregorian ISO date for the caller to focus when the target cell exists.
    pub pending_focus: Option<String>,
    navigate: Callback<MonthStep, Result<(), UseCalendarNavigationError>>,
    pending: Signal<Option<String>>,
}

impl CalendarNavigation {
    /// Step the primary month by `delta`. With an ISO `focused_date`, queue
    /// focus at `focused_date + delta * offset` days (offset defaults to 7).
    /// Pass 1 for horizontal arrows and 7 for vertical arrows. A step without
    /// a focused date does not replace a pending target.
    pub fn navigate_month(
        &self,
        delta: i32,
        focused_date: Option<&str>,
        offset: Option<i32>,
    ) -> Result<(), UseCalendarNavigationError> {
        let target = focused_date
            .map(|iso| parse_iso(iso).ok_or(UseCalendarNavigationError::InvalidDate))
            .transpose()?
            .map(|date| add_days(date, i64::from(delta) * i64::from(offset.unwrap_or(7))))
            .transpose()?;
        self.navigate.call(MonthStep { delta, target })
    }

    /// Clear the request after the target cell has actually received focus.
    pub fn clear_pending_focus(&self) {
        let mut pending = self.pending;
        if pending.peek().is_some() {
            pending.set(None);
        }
    }
}

struct MonthStep {
    delta: i32,
    target: Option<PlainDate>,
}

/// Why navigation or the requested view could not be resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseCalendarNavigationError {
    /// A supplied date was not a valid Gregorian `YYYY-MM-DD` date.
    InvalidDate,
    /// A month or pending date is outside the supported ISO or host-calendar range.
    DateOutOfRange,
}

impl fmt::Display for UseCalendarNavigationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDate => {
                f.write_str("calendar navigation requires a valid YYYY-MM-DD date")
            }
            Self::DateOutOfRange => {
                f.write_str("calendar navigation is outside the supported date range")
            }
        }
    }
}

impl std::error::Error for UseCalendarNavigationError {}

/// Manage visible months and pending cross-month keyboard focus. Call during a
/// component render. Use with Previous/Next controls or compose with
/// [`use_calendar_days`] for a custom grid or dual-month availability picker.
///
/// [`use_calendar_days`]: crate::use_calendar_days
pub fn use_calendar_navigation(
    options: UseCalendarNavigationOptions<'_>,
) -> Result<CalendarNavigation, UseCalendarNavigationError> {
    let locale = use_locale();
    // An explicit calendar bypasses the provider's calendar; share its host
    // capability checks and development warnings, but not its calendar state.
    let calendar = InternationalizationProviderProps::use_calendar_system(Some(options.calendar));
    let mut pending = use_signal(|| None::<String>);
    let mut internal = use_signal(|| match options.focus_date.or(options.initial_value) {
        Some(iso) => parse_iso(iso).ok_or(UseCalendarNavigationError::InvalidDate),
        None => today(),
    });
    let controlled = options.focus_date.zip(options.on_focus_date_change);
    let focus = match controlled {
        Some((iso, _)) => parse_iso(iso).ok_or(UseCalendarNavigationError::InvalidDate),
        None => internal(),
    };
    let first = focus.and_then(|date| month_at(calendar, date, 0));
    let is_dual = options.number_of_months == CalendarMonthCount::Two;
    let on_change = options.on_focus_date_change;
    let is_controlled = controlled.is_some();
    let navigate = use_callback(move |step: MonthStep| {
        let next = month_at(calendar, first?.start, step.delta)?.start;
        if is_dual {
            month_at(calendar, next, 1)?;
        }
        if let Some(target) = step.target {
            pending.set(Some(target.iso()));
        }
        if let Some(change) = on_change {
            change.call(next.iso());
        }
        if !is_controlled {
            internal.set(Ok(next));
        }
        Ok(())
    });

    let first = first?;
    let mut months = vec![first];
    if is_dual {
        months.push(month_at(calendar, first.start, 1)?);
    }
    Ok(CalendarNavigation {
        base_month: first.start,
        visible_months: months.iter().map(|month| month.start).collect(),
        visible_calendar_months: months.iter().map(|month| month.year_month).collect(),
        month_year_label: months
            .iter()
            .map(|month| month.label(calendar, &locale))
            .collect::<Vec<_>>()
            .join(" – "),
        pending_focus: pending(),
        navigate,
        pending,
    })
}

#[derive(Clone, Copy)]
struct Month {
    start: PlainDate,
    year_month: CalendarYearMonth,
    #[cfg(target_arch = "wasm32")]
    length: u8,
}

impl Month {
    fn label(self, _calendar: CalendarSystem<'_>, _locale: &str) -> String {
        #[cfg(target_arch = "wasm32")]
        if let Ok(midpoint) = add_days(self.start, i64::from(self.length / 2))
            && let Ok(label) = intl_month_label(
                _calendar.0,
                _locale,
                midpoint.year,
                midpoint.month,
                midpoint.day,
            )
        {
            return label;
        }
        format!(
            "{} {}",
            MONTHS[usize::from(self.start.month - 1)],
            self.year_month.year
        )
    }
}

fn month_at(
    calendar: CalendarSystem<'_>,
    date: PlainDate,
    delta: i32,
) -> Result<Month, UseCalendarNavigationError> {
    let Some(year_offset) = calendar_year_offset(calendar.0) else {
        #[cfg(target_arch = "wasm32")]
        if let Ok(parts) = temporal_step_month(calendar.0, date.year, date.month, date.day, delta)
            && let [
                year @ 1..=9999,
                month @ 1..=12,
                day @ 1..=31,
                calendar_year,
                calendar_month @ 1..=13,
                length @ 1..=36,
            ] = parts[..]
        {
            return Ok(Month {
                start: PlainDate {
                    year,
                    month: month as u8,
                    day: day as u8,
                },
                year_month: CalendarYearMonth {
                    year: calendar_year,
                    month: calendar_month as u8,
                },
                length: length as u8,
            });
        }
        return Err(UseCalendarNavigationError::DateOutOfRange);
    };
    let index = i64::from(date.year) * 12 + i64::from(date.month - 1) + i64::from(delta);
    let year = index.div_euclid(12);
    if !(1..=9999).contains(&year) {
        return Err(UseCalendarNavigationError::DateOutOfRange);
    }
    let year = year as i32;
    let month = index.rem_euclid(12) as u8 + 1;
    Ok(Month {
        start: PlainDate {
            year,
            month,
            day: 1,
        },
        year_month: CalendarYearMonth {
            year: year + year_offset,
            month,
        },
        #[cfg(target_arch = "wasm32")]
        length: month_length(year as usize, month.into()) as u8,
    })
}

fn parse_iso(iso: &str) -> Option<PlainDate> {
    let (year, month, day) = parse_date(iso)?;
    Some(PlainDate {
        year: year as i32,
        month: month as u8,
        day: day as u8,
    })
}

fn add_days(date: PlainDate, delta: i64) -> Result<PlainDate, UseCalendarNavigationError> {
    let day_index = gregorian_day_index(date.year as usize, date.month.into(), date.day.into());
    let index = day_index
        .checked_add_signed(delta)
        .ok_or(UseCalendarNavigationError::DateOutOfRange)?;
    if index >= gregorian_day_index(10_000, 1, 1) {
        return Err(UseCalendarNavigationError::DateOutOfRange);
    }
    // Locate the last year start at or before the target without walking days.
    let (mut year, mut upper) = (1, 10_000);
    while upper - year > 1 {
        let mid = (year + upper) / 2;
        if gregorian_day_index(mid, 1, 1) <= index {
            year = mid;
        } else {
            upper = mid;
        }
    }
    let mut day = (index - gregorian_day_index(year, 1, 1)) as usize;
    for month in 1..=12 {
        let length = month_length(year, month);
        if day < length {
            return Ok(PlainDate {
                year: year as i32,
                month: month as u8,
                day: day as u8 + 1,
            });
        }
        day -= length;
    }
    Err(UseCalendarNavigationError::DateOutOfRange)
}

#[cfg(target_arch = "wasm32")]
fn today() -> Result<PlainDate, UseCalendarNavigationError> {
    parse_iso(&local_today()).ok_or(UseCalendarNavigationError::DateOutOfRange)
}

#[cfg(not(target_arch = "wasm32"))]
fn today() -> Result<PlainDate, UseCalendarNavigationError> {
    let seconds = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i128::from(elapsed.as_secs()),
        Err(elapsed) => {
            -i128::from(elapsed.duration().as_secs())
                - i128::from(elapsed.duration().subsec_nanos() != 0)
        }
    };
    let days = seconds.div_euclid(86_400) as i64;
    add_days(
        PlainDate {
            year: 1970,
            month: 1,
            day: 1,
        },
        days,
    )
}
