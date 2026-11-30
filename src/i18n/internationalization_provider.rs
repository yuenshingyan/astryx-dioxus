use std::collections::BTreeMap;

use dioxus::prelude::*;

use super::get_locale_direction::{TextDirection, get_locale_direction};
use super::internationalization_context::{InternationalizationContext, LocaleSettings};
use super::use_calendar_system::{resolve_calendar_system, use_calendar_system};
use super::use_direction::use_direction;
use crate::CalendarSystem;

/// Plain-text messages indexed by locale tag and message key.
pub type MessagesByLocale = BTreeMap<String, BTreeMap<String, String>>;

/// Supplies locale, catalogs, text direction, and calendar to descendants.
///
/// The provider renders no wrapper. Set `lang` and `dir` on the document or a
/// wrapping element yourself and keep `dir` in sync with the provider.
#[component]
pub fn InternationalizationProvider(
    locale: String,
    children: Element,
    #[props(default)] messages: MessagesByLocale,
    #[props(default)] overrides: MessagesByLocale,
    /// Explicit text direction. Omit to derive it from the locale.
    #[props(default)]
    dir: Option<TextDirection>,
    /// Requested display calendar, Gregorian by default regardless of locale.
    #[props(default)]
    calendar: Option<CalendarSystem<'static>>,
) -> Element {
    let direction = dir.unwrap_or_else(|| get_locale_direction(&locale));
    let calendar = calendar.map_or_else(CalendarSystem::default, resolve_calendar_system);
    let settings = LocaleSettings::new(&locale, messages, overrides, direction, calendar);
    let mut context =
        use_context_provider(|| InternationalizationContext(Signal::new(settings.clone())));
    if *context.0.peek() != settings {
        context.0.set(settings);
    }
    children
}

impl InternationalizationProviderProps {
    /// Force left-to-right direction without consulting the locale.
    pub const LTR: TextDirection = TextDirection::Ltr;

    /// Force right-to-left direction without consulting the locale.
    pub const RTL: TextDirection = TextDirection::Rtl;

    /// Derive text direction for both a provider and its matching DOM region.
    /// The browser uses `Intl.Locale`; on native targets the fallback covers
    /// common RTL scripts and locales. Set an explicit direction for exact SSR parity.
    pub fn get_locale_direction(locale: &str) -> TextDirection {
        get_locale_direction(locale)
    }

    /// Read the direction of the nearest provider, or LTR outside a provider.
    /// Call during component render. Prefer logical CSS for ordinary layout.
    pub fn use_direction() -> TextDirection {
        use_direction()
    }

    /// Resolve a date consumer's display calendar, preferring its own calendar
    /// to the provider's request. Call during component render. If the runtime
    /// cannot show it, display Gregorian dates without changing the request.
    /// This does not change the representation of stored Gregorian ISO dates.
    pub fn use_calendar_system(
        component_calendar: Option<CalendarSystem<'static>>,
    ) -> CalendarSystem<'static> {
        use_calendar_system(component_calendar)
    }
}
