use dioxus::prelude::*;

use super::internationalization_context::InternationalizationContext;

/// Read the nearest [`InternationalizationProvider`](super::InternationalizationProvider)'s
/// BCP 47 locale tag as supplied, or `en` when there is no provider.
///
/// Call during component render and pass the returned tag to pure formatters
/// or other packages that need an explicit locale. Do not substitute the
/// browser's language or a separate hardcoded display locale.
pub fn use_locale() -> String {
    try_consume_context::<InternationalizationContext>().map_or_else(
        || "en".to_owned(),
        |context| context.0.read().locale.clone(),
    )
}
