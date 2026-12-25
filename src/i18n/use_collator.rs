use std::cell::RefCell;
use std::cmp::Ordering;
#[cfg(not(target_arch = "wasm32"))]
use std::convert::Infallible;
use std::fmt;
use std::rc::Rc;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::{JsValue, wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Object, Reflect};

use super::use_locale::use_locale;

/// Options forwarded to `Intl.Collator`. `None` leaves the option to Intl.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollatorOptions {
    /// Compare digit sequences by numeric value (`item2` before `item10`).
    pub numeric: Option<bool>,
    /// Which letter, accent, and case differences matter.
    pub sensitivity: Option<CollatorSensitivity>,
    /// Whether to ignore punctuation in comparisons.
    pub ignore_punctuation: Option<bool>,
    /// Which case to order first when case matters.
    pub case_first: Option<CollatorCaseFirst>,
    /// Whether to use Intl's sorting or search comparison rules.
    pub usage: Option<CollatorUsage>,
    /// How Intl matches the requested locale to a supported locale.
    pub locale_matcher: Option<CollatorLocaleMatcher>,
    /// A Unicode collation type, such as `phonebk`. Intl validates the value.
    pub collation: Option<String>,
}

/// The standard Intl `sensitivity` option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollatorSensitivity {
    /// Compare base letters.
    Base,
    /// Compare base letters and accents.
    Accent,
    /// Compare base letters and case.
    Case,
    /// Compare base letters, accents, case, and other variant differences.
    Variant,
}

/// The standard Intl `caseFirst` option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollatorCaseFirst {
    /// Uppercase sorts first.
    Upper,
    /// Lowercase sorts first.
    Lower,
    /// Use the locale's default case order (`"false"` in Intl).
    False,
}

/// The standard Intl `usage` option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollatorUsage {
    /// Order strings.
    Sort,
    /// Compare strings for matching; use only the equality result.
    Search,
}

/// The standard Intl `localeMatcher` option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollatorLocaleMatcher {
    /// Use BCP 47 lookup.
    Lookup,
    /// Let the runtime choose its best available match.
    BestFit,
}

/// Failure to construct an Intl collator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollatorError {
    /// This target has no JavaScript Intl runtime.
    Unavailable,
    /// The runtime could not construct a collator for the locale and options.
    ConstructionFailed,
}

impl fmt::Display for CollatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unavailable => "Intl.Collator is unavailable on native targets",
            Self::ConstructionFailed => {
                "Intl.Collator could not be constructed for this locale and options"
            }
        })
    }
}

impl std::error::Error for CollatorError {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Intl, js_name = Collator)]
    type IntlCollator;

    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = Collator)]
    fn new(locale: &str, options: &Object) -> Result<IntlCollator, JsValue>;

    #[wasm_bindgen(method, structural, js_name = compare)]
    fn compare_values(this: &IntlCollator, left: &str, right: &str) -> f64;
}

#[cfg(target_arch = "wasm32")]
fn create_collator(locale: &str, options: &CollatorOptions) -> Result<IntlCollator, JsValue> {
    let settings = Object::new();
    for (name, value) in [
        ("numeric", options.numeric.map(JsValue::from_bool)),
        (
            "sensitivity",
            options.sensitivity.map(|value| {
                JsValue::from_str(match value {
                    CollatorSensitivity::Base => "base",
                    CollatorSensitivity::Accent => "accent",
                    CollatorSensitivity::Case => "case",
                    CollatorSensitivity::Variant => "variant",
                })
            }),
        ),
        (
            "ignorePunctuation",
            options.ignore_punctuation.map(JsValue::from_bool),
        ),
        (
            "caseFirst",
            options.case_first.map(|value| {
                JsValue::from_str(match value {
                    CollatorCaseFirst::Upper => "upper",
                    CollatorCaseFirst::Lower => "lower",
                    CollatorCaseFirst::False => "false",
                })
            }),
        ),
        (
            "usage",
            options.usage.map(|value| {
                JsValue::from_str(match value {
                    CollatorUsage::Sort => "sort",
                    CollatorUsage::Search => "search",
                })
            }),
        ),
        (
            "localeMatcher",
            options.locale_matcher.map(|value| {
                JsValue::from_str(match value {
                    CollatorLocaleMatcher::Lookup => "lookup",
                    CollatorLocaleMatcher::BestFit => "best fit",
                })
            }),
        ),
        (
            "collation",
            options.collation.as_deref().map(JsValue::from_str),
        ),
    ] {
        if let Some(value) = value {
            Reflect::set(&settings, &JsValue::from_str(name), &value)?;
        }
    }
    IntlCollator::new(locale, &settings)
}

/// A browser `Intl.Collator` bound to a locale and options.
pub struct Collator {
    #[cfg(target_arch = "wasm32")]
    inner: IntlCollator,
    #[cfg(not(target_arch = "wasm32"))]
    inner: Infallible,
}

impl Collator {
    #[cfg(target_arch = "wasm32")]
    fn new(locale: &str, options: Option<&CollatorOptions>) -> Result<Self, CollatorError> {
        let defaults = CollatorOptions::default();
        let options = options.unwrap_or(&defaults);
        let inner =
            create_collator(locale, options).map_err(|_| CollatorError::ConstructionFailed)?;
        Ok(Self { inner })
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn new(_locale: &str, _options: Option<&CollatorOptions>) -> Result<Self, CollatorError> {
        Err(CollatorError::Unavailable)
    }

    /// Compare user-visible strings without bypassing the provider's locale.
    pub fn compare(&self, left: &str, right: &str) -> Ordering {
        #[cfg(target_arch = "wasm32")]
        {
            self.inner
                .compare_values(left, right)
                .partial_cmp(&0.0)
                .unwrap_or(Ordering::Equal)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (left, right);
            match self.inner {}
        }
    }
}

struct CollatorMemo<T> {
    locale: String,
    options: Option<Rc<CollatorOptions>>,
    result: T,
}

fn use_collator_with<T: Clone + 'static>(
    options: Option<Rc<CollatorOptions>>,
    build: impl FnOnce(&str, Option<&CollatorOptions>) -> T,
) -> T {
    let locale = use_locale();
    let memo = use_hook(|| Rc::new(RefCell::new(None::<CollatorMemo<T>>)));
    if let Some(previous) = memo.borrow().as_ref()
        && previous.locale == locale
        && match (&previous.options, &options) {
            (Some(old), Some(new)) => Rc::ptr_eq(old, new),
            (None, None) => true,
            _ => false,
        }
    {
        return previous.result.clone();
    }

    let result = build(&locale, options.as_deref());
    memo.replace(Some(CollatorMemo {
        locale,
        options,
        result: result.clone(),
    }));
    result
}

/// Read the nearest [`InternationalizationProvider`](super::InternationalizationProvider)'s
/// locale (`en` outside a provider) and return a memoized browser collator.
/// Reuse the same options `Rc` across renders unless the options change. A new
/// allocation rebuilds the collator even if its contents are equal.
/// Call during component render. Native/SSR targets return [`CollatorError::Unavailable`]
/// rather than silently using a different ordering.
///
/// Use [`Collator::compare`] for string ordering and custom Table comparators:
/// ```
/// use std::rc::Rc;
/// use astryx_dioxus::{CollatorError, TableSortComparator, use_collator};
///
/// fn use_name_comparator() -> Result<TableSortComparator<String>, CollatorError> {
///     let collator = use_collator(None)?;
///     Ok(Rc::new(move |left, right| collator.compare(left, right)))
/// }
/// ```
pub fn use_collator(options: Option<Rc<CollatorOptions>>) -> Result<Rc<Collator>, CollatorError> {
    use_collator_with(options, |locale, options| {
        Collator::new(locale, options).map(Rc::new)
    })
}

#[cfg(test)]
mod tests;
