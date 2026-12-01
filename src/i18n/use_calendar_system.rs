#[cfg(debug_assertions)]
use std::{
    collections::HashSet,
    sync::{LazyLock, Mutex},
};

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use super::internationalization_context::InternationalizationContext;
use crate::CalendarSystem;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/utils/use_calendar_days.js")]
extern "C" {
    #[wasm_bindgen(catch, js_name = temporalDay)]
    fn temporal_day(calendar: &str, year: i32, month: u8, day: u8) -> Result<u8, JsValue>;
}

#[cfg(all(target_arch = "wasm32", debug_assertions))]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = warn)]
    fn console_warn(message: &str);
}

pub(super) fn resolve_calendar_system(
    calendar: CalendarSystem<'static>,
) -> CalendarSystem<'static> {
    if matches!(
        calendar.0,
        "gregory"
            | "iso8601"
            | "buddhist"
            | "roc"
            | "japanese"
            | "persian"
            | "indian"
            | "hebrew"
            | "chinese"
            | "dangi"
            | "coptic"
            | "ethiopic"
            | "ethioaa"
            | "islamic-civil"
            | "islamic-tbla"
            | "islamic-umalqura"
    ) {
        return calendar;
    }
    #[cfg(debug_assertions)]
    warn_once(
        calendar.0,
        "The requested calendar identifier is unsupported; showing Gregorian dates.",
    );
    CalendarSystem::default()
}

pub(super) fn use_calendar_system(
    component_calendar: Option<CalendarSystem<'static>>,
) -> CalendarSystem<'static> {
    let requested = component_calendar
        .map(resolve_calendar_system)
        .unwrap_or_else(|| {
            try_consume_context::<InternationalizationContext>()
                .map_or_else(CalendarSystem::default, |context| context.0.read().calendar)
        });
    if matches!(
        requested.0,
        "gregory" | "iso8601" | "buddhist" | "roc" | "japanese"
    ) {
        return requested;
    }
    #[cfg(target_arch = "wasm32")]
    if temporal_day(requested.0, 2000, 1, 1).is_ok() {
        return requested;
    }
    #[cfg(debug_assertions)]
    warn_once(
        requested.0,
        &format!(
            "The {:?} calendar needs Temporal; showing Gregorian dates. Load a Temporal polyfill that supports this calendar on the server and in the browser.",
            requested.0,
        ),
    );
    CalendarSystem::default()
}

#[cfg(debug_assertions)]
fn warn_once(calendar: &'static str, message: &str) {
    static WARNED: LazyLock<Mutex<HashSet<&'static str>>> =
        LazyLock::new(|| Mutex::new(HashSet::new()));
    if WARNED
        .lock()
        .is_ok_and(|mut warned| warned.insert(calendar))
    {
        #[cfg(target_arch = "wasm32")]
        console_warn(&format!("InternationalizationProvider: {message}"));
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!("InternationalizationProvider: {message}");
    }
}

#[cfg(test)]
mod tests {
    use super::{CalendarSystem, resolve_calendar_system};

    #[test]
    fn retaining_calendar_request_does_not_require_temporal() {
        for id in [
            "gregory",
            "iso8601",
            "buddhist",
            "roc",
            "japanese",
            "persian",
            "indian",
            "hebrew",
            "chinese",
            "dangi",
            "coptic",
            "ethiopic",
            "ethioaa",
            "islamic-civil",
            "islamic-tbla",
            "islamic-umalqura",
        ] {
            assert_eq!(
                resolve_calendar_system(CalendarSystem(id)),
                CalendarSystem(id)
            );
        }
    }
}
