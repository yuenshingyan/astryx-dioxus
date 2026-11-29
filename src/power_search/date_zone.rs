#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

use super::{PowerSearchDateRange, PowerSearchRangePart, PowerSearchRelativeUnit};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/power_search/date_zone.js")]
extern "C" {
    #[wasm_bindgen(js_name = powerSearchNow)]
    fn browser_now() -> f64;
    #[wasm_bindgen(js_name = powerSearchWallTime)]
    fn wall_time(seconds: f64, zone: Option<String>, is_date_only: bool) -> Option<String>;
    #[wasm_bindgen(js_name = powerSearchInstant)]
    fn instant(text: &str, zone: Option<String>) -> f64;
    #[wasm_bindgen(js_name = powerSearchDateLabel)]
    fn date_label(
        seconds: f64,
        zone: Option<String>,
        locale: &str,
        is_date_only: bool,
    ) -> Option<String>;
}

#[derive(Clone, PartialEq)]
pub(super) struct PowerSearchDateContext {
    pub timezone_id: Option<String>,
    pub locale: String,
    pub has_mounted: bool,
}

impl PowerSearchDateContext {
    #[cfg(target_arch = "wasm32")]
    fn zone(&self, is_date_only: bool) -> Option<String> {
        self.timezone_id
            .clone()
            .filter(|zone| !zone.is_empty())
            .or_else(|| is_date_only.then(|| "UTC".to_owned()))
    }

    pub(super) fn describe(&self, seconds: i64, is_date_only: bool) -> String {
        #[cfg(target_arch = "wasm32")]
        if self.has_mounted
            && let Some(label) = date_label(
                seconds as f64,
                self.zone(is_date_only),
                &self.locale,
                is_date_only,
            )
        {
            return label;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = is_date_only;
        format!("{seconds} s since epoch")
    }

    pub(super) fn wall_time(&self, seconds: i64, is_date_only: bool) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            wall_time(seconds as f64, self.zone(is_date_only), is_date_only)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (seconds, is_date_only);
            None
        }
    }

    pub(super) fn instant(&self, text: &str, is_date_only: bool) -> Option<i64> {
        #[cfg(target_arch = "wasm32")]
        {
            let seconds = instant(text, self.zone(is_date_only));
            seconds.is_finite().then_some(seconds as i64)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (text, is_date_only);
            None
        }
    }

    pub(super) fn describe_range(&self, range: &PowerSearchDateRange) -> String {
        let endpoint = |part: &PowerSearchRangePart| match part {
            PowerSearchRangePart::Now => "Now".into(),
            PowerSearchRangePart::Absolute { unix_seconds } => self.describe(*unix_seconds, true),
            PowerSearchRangePart::Relative {
                back_value, unit, ..
            } => {
                let unit = format!("{unit:?}").to_ascii_lowercase();
                let plural = if back_value.unsigned_abs() == 1 {
                    ""
                } else {
                    "s"
                };
                let direction = if *back_value < 0 { "from now" } else { "ago" };
                format!("{} {unit}{plural} {direction}", back_value.unsigned_abs())
            }
        };
        format!("{} – {}", endpoint(&range.start), endpoint(&range.end))
    }
}

#[derive(Clone, Copy)]
pub(super) enum RelativeDirection {
    Past,
    Future,
}

pub(super) fn parse_relative_key(
    key: &str,
) -> Option<(i64, PowerSearchRelativeUnit, RelativeDirection)> {
    let (duration, direction) = key.split_once('_')?;
    let (number, suffix) = duration.split_at(duration.find(|ch: char| !ch.is_ascii_digit())?);
    let value = number.parse().ok()?;
    let unit = match suffix {
        "s" => PowerSearchRelativeUnit::Second,
        "min" => PowerSearchRelativeUnit::Minute,
        "h" => PowerSearchRelativeUnit::Hour,
        "d" => PowerSearchRelativeUnit::Day,
        "w" => PowerSearchRelativeUnit::Week,
        "m" => PowerSearchRelativeUnit::Month,
        "y" => PowerSearchRelativeUnit::Year,
        _ => return None,
    };
    let direction = match direction {
        "ago" => RelativeDirection::Past,
        "from_now" => RelativeDirection::Future,
        _ => return None,
    };
    Some((value, unit, direction))
}

pub(super) fn describe_relative_key(key: &str) -> String {
    let Some((amount, unit, direction)) = parse_relative_key(key) else {
        return key.to_owned();
    };
    let unit = format!("{unit:?}").to_ascii_lowercase();
    let plural = if amount == 1 { "" } else { "s" };
    let direction = match direction {
        RelativeDirection::Past => "ago",
        RelativeDirection::Future => "from now",
    };
    format!("{amount} {unit}{plural} {direction}")
}

pub(super) fn now_seconds() -> i64 {
    #[cfg(target_arch = "wasm32")]
    {
        browser_now() as i64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs() as i64)
    }
}
