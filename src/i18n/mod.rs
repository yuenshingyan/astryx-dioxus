//! Shared internationalization helpers and locale scope.

pub(crate) mod first_strong_direction;
mod get_locale_direction;
mod internationalization_context;
mod internationalization_provider;
mod use_calendar_system;
mod use_collator;
mod use_direction;
mod use_locale;

pub use get_locale_direction::TextDirection;
pub(crate) use internationalization_context::use_message;
pub use internationalization_provider::{
    InternationalizationProvider, InternationalizationProviderProps, MessagesByLocale,
};
pub use use_collator::{
    Collator, CollatorCaseFirst, CollatorError, CollatorLocaleMatcher, CollatorOptions,
    CollatorSensitivity, CollatorUsage, use_collator,
};
pub use use_direction::use_direction;
pub use use_locale::use_locale;
