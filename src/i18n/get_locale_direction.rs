#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Function, Reflect};

/// Text direction supplied to the internationalization context.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextDirection {
    /// Left to right.
    #[default]
    Ltr,
    /// Right to left.
    Rtl,
}

impl TextDirection {
    /// The value to use for the matching DOM `dir` attribute.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Intl, js_name = Locale)]
    type IntlLocale;

    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = Locale)]
    fn new(locale: &str) -> Result<IntlLocale, JsValue>;
}

#[cfg(target_arch = "wasm32")]
fn is_locale_rtl(locale: &str) -> bool {
    fn direction(locale: &str) -> Result<bool, JsValue> {
        let tag = IntlLocale::new(locale)?;
        let method = Reflect::get(tag.as_ref(), &JsValue::from_str("getTextInfo"))?;
        let info = if method.is_function() {
            method.unchecked_into::<Function>().call0(tag.as_ref())?
        } else {
            Reflect::get(tag.as_ref(), &JsValue::from_str("textInfo"))?
        };
        if info.is_null_or_undefined() {
            return Ok(false);
        }
        Ok(Reflect::get(&info, &JsValue::from_str("direction"))?
            .as_string()
            .as_deref()
            == Some("rtl"))
    }
    direction(locale).unwrap_or(false)
}

pub(super) fn get_locale_direction(locale: &str) -> TextDirection {
    if is_locale_rtl(locale) {
        TextDirection::Rtl
    } else {
        TextDirection::Ltr
    }
}

// Native Rust has no Intl.Locale. Match common CLDR script and locale defaults
// so these subtrees can render consistently before hydration. Callers can set
// an explicit direction for cases this limited fallback does not cover.
#[cfg(not(target_arch = "wasm32"))]
fn is_locale_rtl(locale: &str) -> bool {
    fn is_alpha(value: &str) -> bool {
        value.bytes().all(|byte| byte.is_ascii_alphabetic())
    }

    let locale = locale.to_ascii_lowercase();
    if locale.split('-').any(|part| {
        part.is_empty() || part.len() > 8 || !part.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }) {
        return false;
    }
    let mut parts = locale.split('-');
    let Some(language) = parts
        .next()
        .filter(|part| part.len() >= 2 && is_alpha(part))
    else {
        return false;
    };
    let next = parts.next();
    if let Some(script) = next.filter(|part| part.len() == 4 && is_alpha(part)) {
        return matches!(
            script,
            "adlm"
                | "arab"
                | "armi"
                | "avst"
                | "chrs"
                | "elym"
                | "hatr"
                | "hebr"
                | "hung"
                | "khar"
                | "lydi"
                | "mand"
                | "mani"
                | "mend"
                | "merc"
                | "mero"
                | "narb"
                | "nbat"
                | "nkoo"
                | "orkh"
                | "ougr"
                | "palm"
                | "phli"
                | "phlp"
                | "phnx"
                | "prti"
                | "rohg"
                | "samr"
                | "sarb"
                | "sogd"
                | "sogo"
                | "syrc"
                | "thaa"
                | "yezi"
        );
    }
    match (language, next) {
        ("sd", Some("in")) => false,
        ("pa", Some("pk")) | ("az", Some("ir")) | ("uz", Some("af")) => true,
        _ => matches!(
            language,
            "ar" | "arc"
                | "bal"
                | "bgn"
                | "ckb"
                | "dv"
                | "fa"
                | "he"
                | "iw"
                | "khw"
                | "ks"
                | "lrc"
                | "mzn"
                | "nqo"
                | "pnb"
                | "ps"
                | "rhg"
                | "sd"
                | "syr"
                | "ug"
                | "ur"
                | "yi"
                | "ji"
        ),
    }
}
