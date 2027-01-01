#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
use std::{
    collections::HashSet,
    sync::{LazyLock, Mutex},
};

use dioxus::prelude::*;

use super::internationalization_context::InternationalizationContext;
use crate::CalendarSystem;
#[cfg(all(target_arch = "wasm32", debug_assertions))]
use crate::utils::dev_warning::warn_once as warn_platform_once;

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
    if requested.has_temporal_support() {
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
    #[cfg(target_arch = "wasm32")]
    warn_platform_once(
        &format!("calendar-system/{calendar}"),
        "InternationalizationProvider",
        message,
    );
    #[cfg(not(target_arch = "wasm32"))]
    {
        static WARNED: LazyLock<Mutex<HashSet<&'static str>>> =
            LazyLock::new(|| Mutex::new(HashSet::new()));
        if WARNED
            .lock()
            .is_ok_and(|mut warned| warned.insert(calendar))
        {
            eprintln!("InternationalizationProvider: {message}");
        }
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
