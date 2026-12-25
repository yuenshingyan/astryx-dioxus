use super::component::TimestampTooltipFormat;

const MIN_SECOND: i64 = -62_135_596_800;
const MAX_SECOND: i64 = 253_402_300_799;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Instant(i64);

impl Instant {
    pub(super) fn from_seconds(seconds: i64) -> Option<Self> {
        (MIN_SECOND..=MAX_SECOND)
            .contains(&seconds)
            .then(|| Self(seconds * 1000))
    }

    pub(super) fn from_iso(value: &str) -> Option<Self> {
        if !value.is_ascii() {
            return None;
        }
        let (date, rest) = value.split_at_checked(10)?;
        let (year, month, day) = parse_date(date)?;
        let days = days_from_civil(year, month, day);
        let (seconds, millis, offset) = if rest.is_empty() {
            (0, 0, 0)
        } else {
            parse_time(rest.strip_prefix(['T', 't', ' '])?)?
        };
        let instant = Self::from_seconds(days * 86_400 + seconds - offset)?;
        Some(Self(instant.0 + millis))
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn milliseconds(self) -> i64 {
        self.0
    }

    pub(super) fn datetime(self) -> String {
        let (date, time) = self.utc_parts();
        let millis = self.0.rem_euclid(1000);
        if millis == 0 {
            format!("{date}T{time}Z")
        } else {
            format!("{date}T{time}.{millis:03}Z")
        }
    }

    pub(super) fn format_utc(self, format: TimestampTooltipFormat, show_zone: bool) -> String {
        let (date, time) = self.utc_parts();
        let seconds = self.0.div_euclid(1000);
        let days = seconds.div_euclid(86_400);
        let (year, month, day) = civil_date(days);
        let long_month = MONTHS[(month - 1) as usize];
        let short_month = &long_month[..3];
        let weekday = WEEKDAYS[(days + 4).rem_euclid(7) as usize];
        let hour = seconds.div_euclid(3600).rem_euclid(24);
        let meridiem = if hour < 12 { "AM" } else { "PM" };
        let clock_hour = (hour + 11) % 12 + 1;
        let minute = seconds.div_euclid(60).rem_euclid(60);
        let clock = format!("{clock_hour}:{minute:02} {meridiem}");
        let zone = if show_zone { " UTC" } else { "" };
        match format {
            TimestampTooltipFormat::Full => format!(
                "{long_month} {day}, {year} at {clock_hour}:{minute:02}:{:02} {meridiem} UTC",
                seconds.rem_euclid(60)
            ),
            TimestampTooltipFormat::Date => format!("{short_month} {day}, {year}"),
            TimestampTooltipFormat::DateLong => format!("{long_month} {day}, {year}"),
            TimestampTooltipFormat::DateWeekday => {
                format!("{weekday}, {short_month} {day}, {year}")
            }
            TimestampTooltipFormat::DateTime => {
                format!("{short_month} {day}, {year}, {clock}{zone}")
            }
            TimestampTooltipFormat::Time => format!("{clock}{zone}"),
            TimestampTooltipFormat::SystemDate => date,
            TimestampTooltipFormat::SystemDateTime => format!("{date} {time}"),
            TimestampTooltipFormat::SystemTime => time,
            TimestampTooltipFormat::UnixSeconds => seconds.to_string(),
        }
    }

    fn utc_parts(self) -> (String, String) {
        let seconds = self.0.div_euclid(1000);
        let (year, month, day) = civil_date(seconds.div_euclid(86_400));
        let seconds = seconds.rem_euclid(86_400);
        let date = format!("{year:04}-{month:02}-{day:02}");
        let time = format!(
            "{:02}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        );
        (date, time)
    }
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

fn number(string: &str, length: usize) -> Option<i64> {
    (string.len() == length && string.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| string.parse().ok())
        .flatten()
}

fn parse_date(date: &str) -> Option<(i64, i64, i64)> {
    let mut parts = date.split('-');
    let year = number(parts.next()?, 4)?;
    let month = number(parts.next()?, 2)?;
    let day = number(parts.next()?, 2)?;
    if year == 0 || !(1..=12).contains(&month) || !(1..=31).contains(&day) || parts.next().is_some()
    {
        return None;
    }
    let civil = (year, month, day);
    (civil_date(days_from_civil(year, month, day)) == civil).then_some(civil)
}

fn parse_time(time: &str) -> Option<(i64, i64, i64)> {
    let (clock, offset) = if let Some(clock) = time.strip_suffix(['Z', 'z']) {
        (clock, 0)
    } else if let Some(index) = time.find(['+', '-']) {
        let (clock, offset) = time.split_at(index);
        let offset_hour = number(offset.get(1..3)?, 2)?;
        let offset_minute = number(
            offset.get(3..)?.strip_prefix(':').unwrap_or(&offset[3..]),
            2,
        )?;
        if offset_hour >= 24 || offset_minute >= 60 {
            return None;
        }
        let direction = if offset.starts_with('-') { -1 } else { 1 };
        (clock, direction * (offset_hour * 3600 + offset_minute * 60))
    } else {
        (time, 0)
    };
    let mut parts = clock.split(':');
    let hour = number(parts.next()?, 2)?;
    let minute = number(parts.next()?, 2)?;
    let (second, millis) = if let Some(part) = parts.next() {
        if let Some((second, fraction)) = part.split_once('.') {
            if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            let fraction = &fraction[..fraction.len().min(3)];
            (
                number(second, 2)?,
                number(fraction, fraction.len())? * 10_i64.pow(3 - fraction.len() as u32),
            )
        } else {
            (number(part, 2)?, 0)
        }
    } else {
        (0, 0)
    };
    if hour >= 24 || minute >= 60 || second >= 60 || parts.next().is_some() {
        return None;
    }
    Some((hour * 3600 + minute * 60 + second, millis, offset))
}

// March-based Gregorian conversions adapted from Howard Hinnant's public-domain
// civil date algorithms: https://howardhinnant.github.io/date_algorithms.html.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let march_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * march_month + 2) / 5 + day - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}

fn civil_date(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = era * 400 + year_of_era;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = if march_month < 10 {
        march_month + 3
    } else {
        march_month - 9
    };
    (year + i64::from(month <= 2), month, day)
}
