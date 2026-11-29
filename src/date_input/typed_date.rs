// DateInput's typed entry never normalizes an impossible day into another month.
use super::DateInputEntryErrorKind::{Incomplete, Nonexistent, Unreadable};
use super::component::is_valid_date;
use super::{DateInputEntryErrorKind, DateInputFormat};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
export function normalizeDateDigits(text) {
  return text.replace(/\p{Decimal_Number}/gu, digit => {
    const code = digit.codePointAt(0);
    let start = code;
    while (/\p{Decimal_Number}/u.test(String.fromCodePoint(start - 1))) start--;
    return String((code - start) % 10);
  });
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = normalizeDateDigits)]
    fn normalize_date_digits(text: &str) -> String;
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

pub(super) fn format_date(iso: &str, format: DateInputFormat) -> String {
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

pub(super) fn parse(text: &str, is_commit: bool) -> Result<String, DateInputEntryErrorKind> {
    #[cfg(target_arch = "wasm32")]
    let text = normalize_date_digits(text);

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
