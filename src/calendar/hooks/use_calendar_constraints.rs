use std::fmt;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Date;

use super::use_calendar_days::PlainDate;
use crate::calendar::component::{gregorian_day_index, month_length, parse_date};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    /// A native JavaScript `Date` constructed in the host's local time zone.
    #[wasm_bindgen(js_name = Date, typescript_type = "Date")]
    pub type CalendarConstraintDate;

    /// Local Gregorian year (`Date.getFullYear()`).
    #[wasm_bindgen(method, js_name = getFullYear)]
    pub fn get_full_year(this: &CalendarConstraintDate) -> f64;

    /// Local month, January (0) through December (11) (`Date.getMonth()`).
    #[wasm_bindgen(method, js_name = getMonth)]
    pub fn get_month(this: &CalendarConstraintDate) -> f64;

    /// Local day of the month (`Date.getDate()`).
    #[wasm_bindgen(method, js_name = getDate)]
    pub fn get_date(this: &CalendarConstraintDate) -> f64;

    /// Local weekday, Sunday (0) through Saturday (6) (`Date.getDay()`).
    #[wasm_bindgen(method, js_name = getDay)]
    pub fn get_day(this: &CalendarConstraintDate) -> f64;
}

/// A civil-date equivalent of the browser predicate argument for native Rust.
/// It exposes JS-style getters without an instant or host time zone.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug)]
pub struct CalendarConstraintDate(PlainDate);

#[cfg(not(target_arch = "wasm32"))]
impl CalendarConstraintDate {
    /// Gregorian year.
    pub fn get_full_year(&self) -> f64 {
        self.0.year.into()
    }

    /// Month, January (0) through December (11).
    pub fn get_month(&self) -> f64 {
        (self.0.month - 1).into()
    }

    /// Day of the month.
    pub fn get_date(&self) -> f64 {
        self.0.day.into()
    }

    /// Weekday, Sunday (0) through Saturday (6).
    pub fn get_day(&self) -> f64 {
        ((1 + day_index(self.0)) % 7) as f64
    }
}

/// Optional bounds and synchronous rules for selectable calendar dates.
#[derive(Clone, Copy, Default)]
pub struct UseCalendarConstraintsOptions<'a> {
    /// Inclusive earliest date in `YYYY-MM-DD` form.
    pub min: Option<&'a str>,
    /// Inclusive latest date in `YYYY-MM-DD` form.
    pub max: Option<&'a str>,
    /// All predicates must return `true`. Use inexpensive, local checks.
    pub date_constraints: &'a [&'a dyn Fn(CalendarConstraintDate) -> bool],
    /// Inclusive minimum span; does not disable the anchor itself.
    pub min_range_span: Option<u32>,
    /// Inclusive maximum span, in either direction from the anchor.
    pub max_range_span: Option<u32>,
    /// First picked date while choosing an endpoint; `None` disables span checks.
    pub range_anchor: Option<PlainDate>,
}

/// Invalid configuration supplied to [`use_calendar_constraints`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseCalendarConstraintsError {
    /// The minimum is not a valid `YYYY-MM-DD` date.
    MinDate,
    /// The maximum is not a valid `YYYY-MM-DD` date.
    MaxDate,
    /// The anchor is not a valid Gregorian date with a positive year.
    RangeAnchor,
}

impl fmt::Display for UseCalendarConstraintsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MinDate => "minimum date must be a valid YYYY-MM-DD date",
            Self::MaxDate => "maximum date must be a valid YYYY-MM-DD date",
            Self::RangeAnchor => "range anchor must be a valid Gregorian date with a positive year",
        })
    }
}

impl std::error::Error for UseCalendarConstraintsError {}

/// Parsed bounds and a reusable per-cell availability check. It owns no UI state.
pub struct CalendarConstraints<'a> {
    /// Parsed inclusive lower bound, if supplied.
    pub min_date: Option<PlainDate>,
    /// Parsed inclusive upper bound, if supplied.
    pub max_date: Option<PlainDate>,
    options: UseCalendarConstraintsOptions<'a>,
    anchor_index: Option<u64>,
}

impl CalendarConstraints<'_> {
    /// Check bounds and inclusive span limits before running custom predicates.
    /// An invalid Gregorian date is disabled without running predicates.
    /// A picker with a minimum span greater than one must handle a second
    /// activation of the anchor itself (for example, by clearing the anchor).
    pub fn is_date_disabled(&self, date: PlainDate) -> bool {
        if !is_valid_plain_date(date) {
            return true;
        }
        let key = date_key(date);
        if self.min_date.is_some_and(|min| key < date_key(min))
            || self.max_date.is_some_and(|max| key > date_key(max))
        {
            return true;
        }
        if let Some(anchor) = self.anchor_index {
            let span = anchor.abs_diff(day_index(date)) + 1;
            if self
                .options
                .max_range_span
                .is_some_and(|max| span > u64::from(max))
                || (span > 1
                    && self
                        .options
                        .min_range_span
                        .is_some_and(|min| span < u64::from(min)))
            {
                return true;
            }
        }
        // Each rule receives a fresh Date because browser Dates are mutable.
        self.options
            .date_constraints
            .iter()
            .any(|allows| !allows(predicate_date(date)))
    }
}

/// Combine bounds, range-span limits and synchronous availability predicates.
/// Call again with updated options when the picker sets or clears its anchor.
/// No Dioxus context, styles, or asynchronous validation are required.
///
/// # Errors
/// Returns an error for a malformed bound or invalid anchor.
pub fn use_calendar_constraints(
    options: UseCalendarConstraintsOptions<'_>,
) -> Result<CalendarConstraints<'_>, UseCalendarConstraintsError> {
    let min_date = options
        .min
        .map(|iso| parse_bound(iso).ok_or(UseCalendarConstraintsError::MinDate))
        .transpose()?;
    let max_date = options
        .max
        .map(|iso| parse_bound(iso).ok_or(UseCalendarConstraintsError::MaxDate))
        .transpose()?;
    if options
        .range_anchor
        .is_some_and(|date| !is_valid_plain_date(date))
    {
        return Err(UseCalendarConstraintsError::RangeAnchor);
    }
    Ok(CalendarConstraints {
        min_date,
        max_date,
        options,
        anchor_index: options.range_anchor.map(day_index),
    })
}

fn parse_bound(iso: &str) -> Option<PlainDate> {
    let (year, month, day) = parse_date(iso)?;
    Some(PlainDate {
        year: year as i32,
        month: month as u8,
        day: day as u8,
    })
}

fn is_valid_plain_date(date: PlainDate) -> bool {
    date.year > 0
        && (1..=12).contains(&date.month)
        && (1..=month_length(date.year as usize, date.month.into())).contains(&date.day.into())
}

fn date_key(date: PlainDate) -> (i32, u8, u8) {
    (date.year, date.month, date.day)
}

fn day_index(date: PlainDate) -> u64 {
    gregorian_day_index(date.year as usize, date.month.into(), date.day.into())
}

#[cfg(target_arch = "wasm32")]
fn predicate_date(date: PlainDate) -> CalendarConstraintDate {
    // The multi-argument Date constructor treats years 0–99 as 1900–1999.
    let local_date = Date::new_with_year_month_day(0, 0, 1);
    local_date.set_full_year_with_month_date(
        date.year as u32,
        i32::from(date.month) - 1,
        i32::from(date.day),
    );
    local_date.unchecked_into()
}

#[cfg(not(target_arch = "wasm32"))]
fn predicate_date(date: PlainDate) -> CalendarConstraintDate {
    CalendarConstraintDate(date)
}
