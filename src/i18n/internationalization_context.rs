use dioxus::prelude::*;

use super::get_locale_direction::TextDirection;
use super::internationalization_provider::MessagesByLocale;
use crate::CalendarSystem;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct LocaleSettings {
    pub(super) locale: String,
    candidates: Vec<String>,
    messages: MessagesByLocale,
    overrides: MessagesByLocale,
    pub(super) direction: TextDirection,
    pub(super) calendar: CalendarSystem<'static>,
}

impl LocaleSettings {
    pub(super) fn new(
        locale: &str,
        messages: MessagesByLocale,
        overrides: MessagesByLocale,
        direction: TextDirection,
        calendar: CalendarSystem<'static>,
    ) -> Self {
        let catalog_locale = locale.to_ascii_lowercase();
        let mut candidates = Vec::new();
        if !catalog_locale.is_empty() {
            candidates.push(catalog_locale.clone());
            // Strip extensions together before considering parent locales.
            let mut base = catalog_locale
                .match_indices('-')
                .find_map(|(index, _)| {
                    (catalog_locale[index + 1..].split('-').next()?.len() == 1)
                        .then_some(&catalog_locale[..index])
                })
                .unwrap_or(&catalog_locale);
            if base != catalog_locale {
                candidates.push(base.to_owned());
            }
            while let Some((parent, _)) = base.rsplit_once('-') {
                candidates.push(parent.to_owned());
                base = parent;
            }
        }
        Self {
            locale: locale.to_owned(),
            candidates,
            messages: normalize(messages),
            overrides: normalize(overrides),
            direction,
            calendar,
        }
    }

    fn resolve(&self, key: &str) -> Option<&str> {
        [&self.overrides, &self.messages]
            .into_iter()
            .find_map(|catalogs| {
                self.candidates
                    .iter()
                    .find_map(|locale| catalogs.get(locale)?.get(key).map(String::as_str))
            })
    }
}

fn normalize(catalogs: MessagesByLocale) -> MessagesByLocale {
    catalogs
        .into_iter()
        .map(|(locale, catalog)| (locale.to_ascii_lowercase(), catalog))
        .collect()
}

#[derive(Clone, Copy)]
pub(super) struct InternationalizationContext(pub(super) Signal<LocaleSettings>);

pub(crate) fn use_locale() -> String {
    try_consume_context::<InternationalizationContext>()
        .and_then(|context| context.0.read().candidates.first().cloned())
        .unwrap_or_else(|| "en-US".to_owned())
}

pub(crate) fn use_message(key: &str, english: &str) -> String {
    try_consume_context::<InternationalizationContext>().map_or_else(
        || english.to_owned(),
        |context| context.0.read().resolve(key).unwrap_or(english).to_owned(),
    )
}
