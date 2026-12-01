// DateInput's typed entry never normalizes an impossible day into another month.
use super::DateInputEntryErrorKind::{Incomplete, Nonexistent, Unreadable};
use super::component::is_valid_date;
use super::{DateInputEntryErrorKind, DateInputFormat};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/date_input/locale.js")]
extern "C" {
    #[wasm_bindgen(js_name = canonicalDateEntry)]
    fn canonical_date_entry(text: &str, locale: &str) -> String;
    #[wasm_bindgen(js_name = formatLocaleDate)]
    fn format_locale_date(iso: &str, locale: &str, format: &str) -> String;
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub(super) fn format_date(iso: &str, format: DateInputFormat, _locale: &str) -> String {
    if let DateInputFormat::Custom(formatter) = format {
        return formatter.call(iso.to_owned());
    }
    if format == DateInputFormat::SystemDate {
        return iso.to_owned();
    }
    #[cfg(target_arch = "wasm32")]
    {
        let name = match format {
            DateInputFormat::Date => "date",
            DateInputFormat::DateLong => "date_long",
            DateInputFormat::DateWeekday => "date_weekday",
            _ => "",
        };
        let localized = format_locale_date(iso, _locale, name);
        if !localized.is_empty() {
            return localized;
        }
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        iso[..4].parse::<usize>(),
        iso[5..7].parse::<usize>(),
        iso[8..].parse::<usize>(),
    ) else {
        return iso.to_owned();
    };
    let name = MONTHS[month - 1];
    match format {
        DateInputFormat::Date => format!("{} {day}, {year}", &name[..3]),
        DateInputFormat::DateLong => format!("{name} {day}, {year}"),
        DateInputFormat::DateWeekday => {
            let previous = year - 1;
            let days = 365 * previous + previous / 4 - previous / 100 + previous / 400;
            let offset = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][month - 1];
            let leap =
                year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
            let weekday = WEEKDAYS[(days + offset + day + usize::from(month > 2 && leap)) % 7];
            format!("{weekday}, {} {day}, {year}", &name[..3])
        }
        DateInputFormat::SystemDate => iso.to_owned(),
        DateInputFormat::Custom(formatter) => formatter.call(iso.to_owned()),
    }
}

pub(super) fn parse(
    text: &str,
    is_commit: bool,
    _locale: &str,
) -> Result<String, DateInputEntryErrorKind> {
    #[cfg(target_arch = "wasm32")]
    let text = canonical_date_entry(text, _locale);
    #[cfg(target_arch = "wasm32")]
    let text = text.as_str();
    parse_gregorian(text, is_commit)
}

fn parse_gregorian(text: &str, is_commit: bool) -> Result<String, DateInputEntryErrorKind> {
    let tokens: Vec<_> = text
        .split(|ch: char| ch.is_whitespace() || matches!(ch, '-' | '/' | '.' | ','))
        .filter(|token| !token.is_empty())
        .collect();
    let tokens = if tokens
        .first()
        .is_some_and(|token| WEEKDAYS.iter().any(|name| token.eq_ignore_ascii_case(name)))
    {
        &tokens[1..]
    } else {
        &tokens[..]
    };
    let month_name = |token: &str| {
        MONTHS.iter().position(|name| {
            token.eq_ignore_ascii_case(name) || token.eq_ignore_ascii_case(&name[..3])
        })
    };
    let is_number = |token: &str| token.bytes().all(|byte| byte.is_ascii_digit());
    if tokens.len() > 3
        || tokens
            .iter()
            .any(|token| !is_number(token) && month_name(token).is_none())
    {
        return Err(Unreadable);
    }
    let [first, second, third] = tokens else {
        return Err(Incomplete);
    };
    let (year, month, day) = if let Some(month) = month_name(first) {
        (third, Some(month + 1), second)
    } else if let Some(month) = month_name(second) {
        (third, Some(month + 1), first)
    } else if first.len() == 4 {
        (first, second.parse::<usize>().ok(), third)
    } else {
        (third, first.parse::<usize>().ok(), second)
    };
    if year.len() < 4 {
        return Err(Incomplete);
    }
    if !is_number(year) || !is_number(day) {
        return Err(Unreadable);
    }
    let (Some(month), Ok(day)) = (month, day.parse::<usize>()) else {
        return Err(Nonexistent);
    };
    // ISO entry ends with the day, so `2026-01-3` could still become the 30th or 31st.
    if !is_commit && first == year && third.len() == 1 && day <= 3 {
        return Err(Incomplete);
    }
    let date = format!("{year}-{month:02}-{day:02}");
    is_valid_date(&date).then_some(date).ok_or(Nonexistent)
}

#[cfg(test)]
mod tests {
    use super::{Incomplete, Nonexistent, Unreadable, parse_gregorian};

    #[test]
    fn only_unambiguous_dates_complete_while_typing() {
        assert_eq!(parse_gregorian("2028-02-2", false), Err(Incomplete));
        assert_eq!(
            parse_gregorian("2028-02-2", true).as_deref(),
            Ok("2028-02-02")
        );
        assert_eq!(
            parse_gregorian("Feb 29, 2028", false).as_deref(),
            Ok("2028-02-29")
        );
    }

    #[test]
    fn rejected_text_distinguishes_partial_surfaces_from_impossible_days() {
        assert_eq!(parse_gregorian("Feb 29, 202", true), Err(Incomplete));
        assert_eq!(parse_gregorian("Ship by 2028-02-29", true), Err(Unreadable));
        assert_eq!(parse_gregorian("2027-02-29", false), Err(Nonexistent));
    }
}
