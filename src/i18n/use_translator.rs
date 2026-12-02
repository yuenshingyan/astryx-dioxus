use std::collections::BTreeMap;

use dioxus::prelude::*;

use super::full_english_fallback::ENGLISH;
use super::internationalization_context::{InternationalizationContext, LocaleSettings};
use super::message_format;

/// An ICU MessageFormat argument supplied by the caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TranslationValue<'a> {
    /// Text to interpolate or use as a `select` selector.
    String(&'a str),
    /// A number to interpolate, format, or use in a plural expression.
    Number(f64),
    /// A JavaScript Date-compatible instant, in milliseconds since the Unix epoch.
    Date(i64),
}

/// ICU MessageFormat arguments indexed by name.
pub type TranslationValues<'a> = BTreeMap<&'a str, TranslationValue<'a>>;

/// A stable, copyable handle to the active translation scope.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Translator(Option<Signal<LocaleSettings>>);

impl Translator {
    /// Resolves `key` against provider overrides, provider catalogs, then shipped English.
    /// Missing keys return the key itself. Pass `None` to return the message verbatim.
    /// Invalid arguments and unsupported formats also leave the message verbatim.
    /// Browser builds use `Intl` for number, plural, and date/time formatting;
    /// native builds use English number/plural rules and do not format dates/times.
    pub fn translate(self, key: &str, values: Option<&TranslationValues<'_>>) -> String {
        let settings = self.0.as_ref().and_then(|signal| signal.try_read().ok());
        let locale = settings
            .as_ref()
            .map_or("en", |scope| scope.locale.as_str());
        let Some(message) = settings
            .as_ref()
            .and_then(|scope| scope.resolve(key))
            .or_else(|| {
                let index = ENGLISH
                    .binary_search_by(|(entry, _)| entry.cmp(&key))
                    .ok()?;
                Some(ENGLISH[index].1)
            })
        else {
            return key.to_owned();
        };
        values
            .and_then(|values| message_format::format(message, locale, values))
            .unwrap_or_else(|| message.to_owned())
    }
}

/// Captures the nearest [`InternationalizationProvider`](super::InternationalizationProvider)'s
/// translator, or shipped English when there is no provider.
/// Call this hook in a component. The handle can be reused in render, event handlers,
/// and effects during the component's lifetime, and reads the latest provider settings.
pub fn use_translator() -> Translator {
    Translator(try_consume_context::<InternationalizationContext>().map(|context| context.0))
}
