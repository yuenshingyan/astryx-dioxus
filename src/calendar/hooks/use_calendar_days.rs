use std::fmt;
#[cfg(debug_assertions)]
use std::{
    collections::HashSet,
    sync::{LazyLock, Mutex},
};

#[cfg(all(target_arch = "wasm32", debug_assertions))]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(target_arch = "wasm32")]
use self::temporal::TemporalCalendar;

use crate::calendar::component::{first_weekday, month_length};
use crate::calendar::weekday_header_names::weekday_header_names;
use crate::i18n::use_locale;

#[cfg(target_arch = "wasm32")]
pub(super) mod temporal;

#[cfg(all(target_arch = "wasm32", debug_assertions))]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = warn)]
    fn console_warn(message: &str);
}

/// The calendar identifier that numbers the requested year, month, and days.
///
/// `gregory` (default), `iso8601`, `buddhist`, `roc`, and `japanese` do not
/// require Temporal. Other identifiers (such as `hebrew`, `coptic`, and
/// `ethiopic`) use Temporal on Wasm when the host supports the calendar. Without
/// it, the input uses Gregorian numbering, with a once-per-calendar warning in
/// debug builds. The provider's calendar is not consulted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarSystem<'a>(pub &'a str);

#[cfg(target_arch = "wasm32")]
impl CalendarSystem<'_> {
    pub(crate) fn has_temporal_support(self) -> bool {
        TemporalCalendar::new(self.0).is_some_and(|calendar| calendar.is_supported())
    }
}

impl Default for CalendarSystem<'_> {
    fn default() -> Self {
        Self("gregory")
    }
}

/// Required calendar-relative year and 1-based month, plus grid settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseCalendarDaysOptions<'a> {
    /// Year as numbered by the selected calendar.
    pub year: i32,
    /// Ordinal month in that year (January is 1; a Hebrew leap year has 13).
    /// An ordinal beyond the end of the year is constrained to the last month.
    pub month: u8,
    /// First column: Sunday (0, default) through Saturday (6).
    pub week_starts_on: u8,
    /// Use only the rows needed, rather than the default fixed six rows.
    pub has_variable_row_count: bool,
    /// Calendar used for numbering, independently of the provider's locale.
    pub calendar: CalendarSystem<'a>,
}

impl UseCalendarDaysOptions<'_> {
    /// Create a Sunday-first Gregorian grid with six rows.
    pub fn new(year: i32, month: u8) -> Self {
        Self {
            year,
            month,
            week_starts_on: 0,
            has_variable_row_count: false,
            calendar: CalendarSystem::default(),
        }
    }
}

/// A date without a time or time zone, always in Gregorian fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlainDate {
    /// Gregorian year (astronomical numbering).
    pub year: i32,
    /// 1-based Gregorian month.
    pub month: u8,
    /// 1-based Gregorian day.
    pub day: u8,
}

impl PlainDate {
    pub(super) fn iso(self) -> String {
        let Self { year, month, day } = self;
        if (0..=9999).contains(&year) {
            format!("{year:04}-{month:02}-{day:02}")
        } else {
            format!("{year:+07}-{month:02}-{day:02}")
        }
    }

    fn gregorian_year_in_cycle(self) -> usize {
        // Gregorian weekday and leap-year patterns repeat every 400 years.
        400 + self.year.rem_euclid(400) as usize
    }

    fn weekday(self) -> usize {
        (first_weekday(self.gregorian_year_in_cycle(), self.month.into()) + usize::from(self.day)
            - 1)
            % 7
    }

    fn month_length(self) -> u8 {
        month_length(self.gregorian_year_in_cycle(), self.month.into()) as u8
    }

    fn previous(self) -> Self {
        if self.day > 1 {
            return Self {
                day: self.day - 1,
                ..self
            };
        }
        let mut date = if self.month == 1 {
            Self {
                year: self.year - 1,
                month: 12,
                day: 1,
            }
        } else {
            Self {
                month: self.month - 1,
                ..self
            }
        };
        date.day = date.month_length();
        date
    }

    fn next(self) -> Self {
        if self.day < self.month_length() {
            Self {
                day: self.day + 1,
                ..self
            }
        } else if self.month < 12 {
            Self {
                month: self.month + 1,
                day: 1,
                ..self
            }
        } else {
            Self {
                year: self.year + 1,
                month: 1,
                day: 1,
            }
        }
    }
}

/// One cell of the grid, including real dates from adjacent calendar months.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    /// Gregorian date fields.
    pub date: PlainDate,
    /// Gregorian ISO date (`YYYY-MM-DD`, with an expanded year outside 0000–9999).
    pub iso: String,
    /// Whether the date is outside the requested calendar month.
    pub is_outside: bool,
    /// Day of the month in the selected calendar, including for filler dates.
    pub day_number: u8,
}

/// A month grid's data. Rendering and interaction are owned by the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarDays {
    days: Vec<CalendarDay>,
    /// Locale header names in column order, independent of calendar numbering.
    pub day_names: [String; 7],
}

impl CalendarDays {
    /// Every cell, including filler days, in row-major order.
    pub fn days(&self) -> &[CalendarDay] {
        &self.days
    }

    /// The same cells grouped into rows of seven, without copying.
    pub fn weeks(&self) -> impl ExactSizeIterator<Item = &[CalendarDay; 7]> {
        self.days.as_chunks::<7>().0.iter()
    }

    /// Number of cells: 42 for a fixed grid, or seven times the needed weeks.
    pub fn total_cells(&self) -> usize {
        self.days.len()
    }
}

/// Why the requested month grid could not be produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseCalendarDaysError {
    /// The first weekday was not in `0..=6`.
    InvalidWeekStart,
    /// The month was zero, or the date or its filler cells exceed the engine's range.
    InvalidMonth,
}

impl fmt::Display for UseCalendarDaysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWeekStart => f.write_str("week_starts_on must be between 0 and 6"),
            Self::InvalidMonth => f.write_str(
                "the month grid is outside the supported date range or the month is zero",
            ),
        }
    }
}

impl std::error::Error for UseCalendarDaysError {}

/// Build a month grid for a compact availability table or a mini calendar.
///
/// Call from a component to use its provider locale. Dim [`CalendarDay::is_outside`]
/// dates when appropriate and use [`CalendarDays::day_names`] for the header.
/// This hook provides no selection, keyboard navigation, or grid semantics;
/// prefer [`Calendar`] for an interactive date picker.
///
/// [`Calendar`]: crate::Calendar
pub fn use_calendar_days(
    options: UseCalendarDaysOptions<'_>,
) -> Result<CalendarDays, UseCalendarDaysError> {
    let locale = use_locale();
    if options.week_starts_on >= 7 {
        return Err(UseCalendarDaysError::InvalidWeekStart);
    }
    if options.month == 0 {
        return Err(UseCalendarDaysError::InvalidMonth);
    }
    let (first, length, numbering) = resolve_month(options)?;
    let days = lay_out_month(
        first,
        length,
        options.week_starts_on,
        options.has_variable_row_count,
        |date| numbering.day_of_month(options.calendar, date),
    )?;
    let mut day_names = weekday_header_names(&locale);
    day_names.rotate_left(options.week_starts_on.into());
    Ok(CalendarDays { days, day_names })
}

fn lay_out_month(
    first: PlainDate,
    length: usize,
    week_starts_on: u8,
    has_variable_row_count: bool,
    outside_day_number: impl Fn(PlainDate) -> Result<u8, UseCalendarDaysError>,
) -> Result<Vec<CalendarDay>, UseCalendarDaysError> {
    let leading = (first.weekday() + 7 - usize::from(week_starts_on)) % 7;
    let end = leading + length;
    let total_cells = if has_variable_row_count {
        end.div_ceil(7) * 7
    } else {
        42
    };
    let mut date = (0..leading).fold(first, |day, _| day.previous());
    (0..total_cells)
        .map(|slot| {
            let is_outside = slot < leading || slot >= end;
            let day_number = if is_outside {
                outside_day_number(date)?
            } else {
                (slot - leading + 1) as u8
            };
            let cell = CalendarDay {
                date,
                iso: date.iso(),
                is_outside,
                day_number,
            };
            date = date.next();
            Ok(cell)
        })
        .collect()
}

#[derive(Clone, Copy)]
enum DayNumbering {
    Gregorian,
    #[cfg(target_arch = "wasm32")]
    Temporal,
}

impl DayNumbering {
    fn day_of_month(
        self,
        _calendar: CalendarSystem<'_>,
        date: PlainDate,
    ) -> Result<u8, UseCalendarDaysError> {
        match self {
            Self::Gregorian => Ok(date.day),
            #[cfg(target_arch = "wasm32")]
            Self::Temporal => TemporalCalendar::new(_calendar.0)
                .and_then(|calendar| calendar.date(date))
                .and_then(|date| date.day())
                .ok_or(UseCalendarDaysError::InvalidMonth),
        }
    }
}

fn resolve_month(
    options: UseCalendarDaysOptions<'_>,
) -> Result<(PlainDate, usize, DayNumbering), UseCalendarDaysError> {
    let UseCalendarDaysOptions {
        year,
        month,
        calendar: CalendarSystem(calendar),
        ..
    } = options;
    let year_offset = match calendar_year_offset(calendar) {
        Some(offset) => -offset,
        None => {
            #[cfg(target_arch = "wasm32")]
            if let Some(temporal) =
                TemporalCalendar::new(calendar).filter(TemporalCalendar::is_supported)
            {
                // Invalid dates in supported calendars are errors, not a reason
                // to silently reinterpret calendar-relative fields as Gregorian.
                let first = temporal
                    .reference_date()
                    .and_then(|date| {
                        date.with_fields(&[("year", year), ("month", month.into()), ("day", 1)])
                    })
                    .ok_or(UseCalendarDaysError::InvalidMonth)?;
                return first
                    .iso_date()
                    .zip(first.days_in_month())
                    .map(|(date, length)| (date, usize::from(length), DayNumbering::Temporal))
                    .ok_or(UseCalendarDaysError::InvalidMonth);
            }
            #[cfg(debug_assertions)]
            warn_unavailable_calendar(calendar);
            0
        }
    };
    let year = year
        .checked_add(year_offset)
        .filter(|year| (-271_821..=275_760).contains(year))
        .ok_or(UseCalendarDaysError::InvalidMonth)?;
    let first = PlainDate {
        year,
        month: month.min(12),
        day: 1,
    };
    Ok((
        first,
        usize::from(first.month_length()),
        DayNumbering::Gregorian,
    ))
}

pub(super) fn calendar_year_offset(calendar: &str) -> Option<i32> {
    match calendar {
        "gregory" | "iso8601" | "japanese" => Some(0),
        "buddhist" => Some(543),
        "roc" => Some(-1911),
        _ => None,
    }
}

#[cfg(debug_assertions)]
fn warn_unavailable_calendar(calendar: &str) {
    static WARNED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
    let should_warn = WARNED
        .lock()
        .is_ok_and(|mut warned| warned.insert(calendar.to_owned()));
    if should_warn {
        let message = format!(
            "use_calendar_days: Temporal support for {calendar:?} is unavailable; using Gregorian numbering."
        );
        #[cfg(target_arch = "wasm32")]
        console_warn(&message);
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!("{message}");
    }
}

#[cfg(test)]
mod tests {
    use super::{PlainDate, lay_out_month};

    #[test]
    fn short_month_row_counts_cover_every_week_start_and_fixed_mode() {
        // Both Coptic and Ethiopic epagomenal months have five or six days.
        // Calendar conversion is host-owned; this tests the shared Rust layout.
        let first = PlainDate {
            year: 2023,
            month: 9,
            day: 6,
        };
        for length in [5, 6] {
            for week_starts_on in 0..7 {
                let leading = (3 + 7 - usize::from(week_starts_on)) % 7;
                for has_variable_row_count in [false, true] {
                    let cells = lay_out_month(
                        first,
                        length,
                        week_starts_on,
                        has_variable_row_count,
                        |date| Ok(date.day),
                    )
                    .unwrap();
                    let rows = if has_variable_row_count {
                        (leading + length).div_ceil(7)
                    } else {
                        6
                    };
                    assert_eq!(cells.len(), rows * 7);
                    assert_eq!(cells[leading].date, first);
                    assert_eq!(cells.iter().filter(|day| !day.is_outside).count(), length);
                    for (index, cell) in cells.iter().enumerate() {
                        assert_eq!(
                            cell.is_outside,
                            index < leading || index >= leading + length
                        );
                        if !cell.is_outside {
                            assert_eq!(usize::from(cell.day_number), index - leading + 1);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn short_thirteenth_month_needs_one_or_two_rows() {
        // Coptic Nasie 1739 starts on Wednesday September 6 and lasts six days.
        let first = PlainDate {
            year: 2023,
            month: 9,
            day: 6,
        };
        let day_number = |date: PlainDate| {
            Ok(if date.day < 6 {
                25 + date.day
            } else {
                date.day - 11
            })
        };
        let one_row = lay_out_month(first, 6, 3, true, day_number).unwrap();
        assert_eq!(one_row.len(), 7);
        assert_eq!(one_row[0].iso, "2023-09-06");
        assert_eq!(one_row[0].day_number, 1);
        assert_eq!(one_row[5].day_number, 6);
        assert_eq!(one_row[6].iso, "2023-09-12");
        assert_eq!(one_row[6].day_number, 1);
        assert!(one_row[6].is_outside);

        let two_rows = lay_out_month(first, 6, 0, true, day_number).unwrap();
        assert_eq!(two_rows.len(), 14);
        assert_eq!(two_rows[2].iso, "2023-09-05");
        assert_eq!(two_rows[2].day_number, 30);
        assert!(two_rows[2].is_outside);
        assert!(!two_rows[3].is_outside);
    }
}
