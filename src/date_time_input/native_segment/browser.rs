use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Date, Object, Reflect};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Intl, js_name = DateTimeFormat)]
    type DateTimeFormatter;

    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = DateTimeFormat)]
    fn new(locale: &str, options: &Object) -> Result<DateTimeFormatter, JsValue>;

    #[wasm_bindgen(method, catch, structural, js_name = format)]
    fn format_date(this: &DateTimeFormatter, date: &Date) -> Result<String, JsValue>;

    #[wasm_bindgen(method, catch, structural, js_name = resolvedOptions)]
    fn resolved_options(this: &DateTimeFormatter) -> Result<Object, JsValue>;
}

fn formatter(locale: &str, options: &Object) -> Result<DateTimeFormatter, JsValue> {
    DateTimeFormatter::new(locale, options).or_else(|_| DateTimeFormatter::new("en-US", options))
}

fn options(values: &[(&str, &str)]) -> Result<Object, JsValue> {
    let object = Object::new();
    for (name, value) in values {
        Reflect::set(&object, &JsValue::from_str(name), &JsValue::from_str(value))?;
    }
    Ok(object)
}

pub(super) fn format_display(
    date: &str,
    time: &str,
    locale: &str,
    hour_cycle: Option<&str>,
) -> Result<(Option<String>, Option<String>), JsValue> {
    // Treat the supplied date and time as wall-clock fields, never as instants
    // to convert into the viewer's current time zone.
    let date_text = if date.is_empty() {
        None
    } else {
        let settings = options(&[
            ("calendar", "gregory"),
            ("timeZone", "UTC"),
            ("year", "numeric"),
            ("month", "long"),
            ("day", "numeric"),
        ])?;
        let value = Date::new(&JsValue::from_str(&format!("{date}T00:00:00Z")));
        Some(formatter(locale, &settings)?.format_date(&value)?)
    };
    let time_text = if time.is_empty() {
        None
    } else {
        let is_twelve_hour = match hour_cycle {
            Some(cycle) => cycle == "h12",
            None => {
                let probe = formatter(locale, &options(&[("hour", "numeric")])?)?;
                let resolved = probe.resolved_options()?;
                Reflect::get(resolved.as_ref(), &JsValue::from_str("hour12"))?.as_bool()
                    == Some(true)
            }
        };
        let settings = options(&[
            ("timeZone", "UTC"),
            ("hourCycle", if is_twelve_hour { "h12" } else { "h23" }),
            ("hour", if is_twelve_hour { "numeric" } else { "2-digit" }),
            ("minute", "2-digit"),
        ])?;
        let length = time.encode_utf16().count();
        if length == 8 {
            Reflect::set(&settings, &"second".into(), &"2-digit".into())?;
        }
        let iso_time = if length == 5 {
            format!("{time}:00")
        } else {
            time.to_owned()
        };
        let value = Date::new(&JsValue::from_str(&format!("2000-01-01T{iso_time}Z")));
        Some(formatter(locale, &settings)?.format_date(&value)?)
    };
    Ok((date_text, time_text))
}
