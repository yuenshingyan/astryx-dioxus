use std::cell::RefCell;
use std::collections::HashMap;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Intl::{DateTimeFormat, Locale};
use web_sys::js_sys::{Array, Date, Function, JsString, Object, Reflect, global};

use super::PlainDate;

thread_local! {
    static MONTH_FORMATTERS: RefCell<HashMap<(String, String), DateTimeFormat>> = RefCell::default();
}

pub(super) fn intl_month_label(
    calendar: &str,
    locale: &str,
    midpoint: PlainDate,
) -> Option<String> {
    let date = Date::new(&JsValue::from(0));
    date.set_utc_full_year_with_month_date(
        midpoint.year as u32,
        i32::from(midpoint.month) - 1,
        i32::from(midpoint.day),
    );
    let formatter = month_formatter(calendar, locale)?;
    let value = Reflect::apply(
        &formatter.format(),
        &JsValue::UNDEFINED,
        &Array::of1(date.as_ref()),
    )
    .ok()?;
    let label = value.as_string()?;
    let language = String::from(Locale::new(locale).ok()?.language());
    if !matches!(
        language.as_str(),
        "es" | "fr" | "it" | "nl" | "pl" | "ru" | "uk"
    ) {
        return Some(label);
    }
    let first = label.chars().next()?;
    let upper = JsString::from(first).to_locale_upper_case(Some(locale));
    Some(String::from(upper) + &label[first.len_utf8()..])
}

fn month_formatter(calendar: &str, locale: &str) -> Option<DateTimeFormat> {
    let key = (locale.to_owned(), calendar.to_owned());
    MONTH_FORMATTERS.with(|cache| {
        if let Some(formatter) = cache.borrow().get(&key) {
            return Some(formatter.clone());
        }
        let calendar = if calendar == "iso8601" {
            "gregory"
        } else {
            calendar
        };
        let options = Object::new();
        for (name, value) in [
            ("calendar", calendar),
            ("month", "long"),
            ("year", "numeric"),
            ("timeZone", "UTC"),
        ] {
            if !Reflect::set(
                &options,
                &JsValue::from_str(name),
                &JsValue::from_str(value),
            )
            .ok()?
            {
                return None;
            }
        }
        // Catch invalid locale tags and fall back to the Rust label in the caller.
        let intl = Reflect::get(global().as_ref(), &JsValue::from_str("Intl")).ok()?;
        let constructor = Reflect::get(&intl, &JsValue::from_str("DateTimeFormat"))
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let args = [JsValue::from_str(locale), options.into()]
            .into_iter()
            .collect::<Array>();
        let formatter = Reflect::construct(&constructor, &args)
            .ok()?
            .unchecked_into::<DateTimeFormat>();
        cache.borrow_mut().insert(key, formatter.clone());
        Some(formatter)
    })
}
