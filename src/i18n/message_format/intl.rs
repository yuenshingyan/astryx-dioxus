#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/src/i18n/message_format/intl.js")]
    extern "C" {
        #[wasm_bindgen(catch, js_name = formatNumber)]
        pub(super) fn format_number(
            locale: &str,
            value: f64,
            style: &str,
        ) -> Result<String, JsValue>;
        #[wasm_bindgen(catch, js_name = pluralCategory)]
        pub(super) fn plural_category(
            locale: &str,
            value: f64,
            is_ordinal: bool,
        ) -> Result<String, JsValue>;
        #[wasm_bindgen(catch, js_name = formatDateTime)]
        pub(super) fn format_date_time(
            locale: &str,
            value: f64,
            is_time: bool,
            style: &str,
        ) -> Result<String, JsValue>;
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn number(locale: &str, value: f64, style: &str) -> Option<String> {
    browser::format_number(locale, value, style).ok()
}

#[cfg(target_arch = "wasm32")]
pub(super) fn plural(locale: &str, value: f64, is_ordinal: bool) -> Option<String> {
    browser::plural_category(locale, value, is_ordinal).ok()
}

#[cfg(target_arch = "wasm32")]
pub(super) fn date_time(locale: &str, value: i64, is_time: bool, style: &str) -> Option<String> {
    browser::format_date_time(locale, value as f64, is_time, style).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn number(_locale: &str, mut value: f64, style: &str) -> Option<String> {
    let (digits, suffix) = match style {
        "" => (3, ""),
        "integer" => (0, ""),
        "percent" => {
            value *= 100.0;
            (0, "%")
        }
        _ => return None,
    };
    if !value.is_finite() {
        return None;
    }
    let decimal = format!("{:.*}", digits, value.abs());
    let (integer, fraction) = decimal.split_once('.').unwrap_or((&decimal, ""));
    let mut output = String::new();
    if value.is_sign_negative() {
        output.push('-');
    }
    for (index, digit) in integer.bytes().enumerate() {
        if index != 0 && (integer.len() - index).is_multiple_of(3) {
            output.push(',');
        }
        output.push(char::from(digit));
    }
    let fraction = fraction.trim_end_matches('0');
    if !fraction.is_empty() {
        output.push('.');
        output.push_str(fraction);
    }
    output.push_str(suffix);
    Some(output)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn plural(_locale: &str, value: f64, is_ordinal: bool) -> Option<String> {
    let value = value.abs();
    if !value.is_finite() {
        return None;
    }
    let category =
        if is_ordinal && value.fract() == 0.0 && !(11.0..=13.0).contains(&(value % 100.0)) {
            match value % 10.0 {
                1.0 => "one",
                2.0 => "two",
                3.0 => "few",
                _ => "other",
            }
        } else if !is_ordinal && value == 1.0 {
            "one"
        } else {
            "other"
        };
    Some(category.to_owned())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn date_time(
    _locale: &str,
    _value: i64,
    _is_time: bool,
    _style: &str,
) -> Option<String> {
    None
}
