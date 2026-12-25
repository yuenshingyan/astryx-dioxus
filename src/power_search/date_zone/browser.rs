use std::collections::BTreeMap;

use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Date, Object, Reflect};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Intl, js_name = DateTimeFormat)]
    type DateFormat;

    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = DateTimeFormat)]
    fn new(locale: &str, options: &Object) -> Result<DateFormat, JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = formatToParts)]
    fn parts(this: &DateFormat, timestamp: f64) -> Result<Array, JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = format)]
    fn text(this: &DateFormat, timestamp: f64) -> Result<String, JsValue>;
}

fn options(zone: Option<&str>, entries: &[(&str, &str)]) -> Result<Object, JsValue> {
    let settings = Object::new();
    if let Some(zone) = zone {
        Reflect::set(&settings, &"timeZone".into(), &zone.into())?;
    }
    for (name, value) in entries {
        Reflect::set(
            &settings,
            &JsValue::from_str(name),
            &JsValue::from_str(value),
        )?;
    }
    Ok(settings)
}

fn wall_formatter(zone: Option<&str>) -> Result<DateFormat, JsValue> {
    DateFormat::new(
        "en-CA",
        &options(
            zone,
            &[
                ("calendar", "gregory"),
                ("numberingSystem", "latn"),
                ("hourCycle", "h23"),
                ("year", "numeric"),
                ("month", "2-digit"),
                ("day", "2-digit"),
                ("hour", "2-digit"),
                ("minute", "2-digit"),
                ("second", "2-digit"),
            ],
        )?,
    )
}

fn wall_fields(formatter: &DateFormat, timestamp: f64) -> Result<String, JsValue> {
    let parts = formatter
        .parts(timestamp)?
        .iter()
        .map(|part| {
            let kind = Reflect::get(&part, &"type".into())?.as_string();
            let value = Reflect::get(&part, &"value".into())?.as_string();
            kind.zip(value)
                .ok_or_else(|| JsValue::from_str("Intl returned an invalid date part"))
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let field = |name: &str| {
        parts
            .get(name)
            .ok_or_else(|| JsValue::from_str("Intl omitted a wall-clock date field"))
    };
    let year = field("year")?;
    let year = if year.len() < 4 {
        format!("{year:0>4}")
    } else {
        year.to_owned()
    };
    Ok(format!(
        "{year}-{}-{}T{}:{}:{}",
        field("month")?,
        field("day")?,
        field("hour")?,
        field("minute")?,
        field("second")?
    ))
}

pub(super) fn browser_now() -> f64 {
    (Date::now() / 1000.0).floor()
}

pub(super) fn wall_time(seconds: f64, zone: Option<String>, is_date_only: bool) -> Option<String> {
    let formatter = wall_formatter(zone.as_deref()).ok()?;
    let wall = wall_fields(&formatter, seconds * 1000.0).ok()?;
    wall.get(..if is_date_only { 10 } else { 16 })
        .map(str::to_owned)
}

fn valid_entry(text: &str) -> bool {
    let bytes = text.as_bytes();
    if !matches!(bytes.len(), 10 | 16) {
        return false;
    }
    bytes.iter().enumerate().all(|(index, byte)| match index {
        4 | 7 => *byte == b'-',
        10 => *byte == b'T',
        13 => *byte == b':',
        _ => byte.is_ascii_digit(),
    })
}

fn instant_result(text: &str, zone: Option<&str>) -> Result<f64, JsValue> {
    if !valid_entry(text) {
        return Ok(f64::NAN);
    }
    let suffix = if text.len() == 10 { "T00:00Z" } else { "Z" };
    let wall = Date::parse(&format!("{text}{suffix}"));
    if !wall.is_finite() || !String::from(Date::new(&wall.into()).to_iso_string()).starts_with(text)
    {
        return Ok(f64::NAN);
    }
    let formatter = wall_formatter(zone)?;
    let offset_at = |instant| -> Result<f64, JsValue> {
        let fields = wall_fields(&formatter, instant)?;
        Ok(Date::parse(&format!("{fields}Z")) - instant)
    };
    let day = 86_400_000.0;
    let before = offset_at(wall - day)?;
    let after = offset_at(wall + day)?;
    let mut earliest: Option<f64> = None;
    for offset in [before, after] {
        let candidate = wall - offset;
        if offset_at(candidate)? == offset {
            earliest = Some(earliest.map_or(candidate, |previous| previous.min(candidate)));
        }
    }
    // Compatible disambiguation: earlier repeated instant, or advance into a gap.
    Ok(earliest.unwrap_or(wall - before) / 1000.0)
}

pub(super) fn instant(text: &str, zone: Option<String>) -> f64 {
    instant_result(text, zone.as_deref()).unwrap_or(f64::NAN)
}

pub(super) fn date_label(
    seconds: f64,
    zone: Option<String>,
    locale: &str,
    is_date_only: bool,
) -> Option<String> {
    let settings = options(zone.as_deref(), &[("dateStyle", "medium")]).ok()?;
    if !is_date_only {
        Reflect::set(&settings, &"timeStyle".into(), &"short".into()).ok()?;
    }
    DateFormat::new(locale, &settings)
        .ok()?
        .text(seconds * 1000.0)
        .ok()
}
