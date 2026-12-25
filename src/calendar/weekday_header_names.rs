// Copyright (c) Meta Platforms, Inc. and affiliates.
// Ported from Astryx’s weekdayHeaderNames.generated.ts (Unicode CLDR 48.2.0).

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Intl::{DateTimeFormat, Locale, Segmenter};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Array, Function, Object, Reflect, global, try_iter};

const ENGLISH: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const GENERATED: &[(&str, [&str; 7])] = &[
    ("af", ["So.", "Ma.", "Di.", "Wo.", "Do.", "Vr.", "Sa."]),
    (
        "ar",
        ["أحد", "إثنين", "ثلاثاء", "أربعاء", "خميس", "جمعة", "سبت"],
    ),
    (
        "ar-sa",
        ["أحد", "إثنين", "ثلاثاء", "أربعاء", "خميس", "جمعة", "سبت"],
    ),
    ("ca", ["dg.", "dl.", "dt.", "dc.", "dj.", "dv.", "ds."]),
    ("cs", ["ne", "po", "út", "st", "čt", "pá", "so"]),
    ("da", ["sø.", "ma.", "ti.", "on.", "to.", "fr.", "lø."]),
    ("de", ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"]),
    ("el", ["Κυρ", "Δευ", "Τρί", "Τετ", "Πέμ", "Παρ", "Σάβ"]),
    ("es", ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"]),
    ("fi", ["su", "ma", "ti", "ke", "to", "pe", "la"]),
    (
        "fr",
        ["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."],
    ),
    ("he", ["א׳", "ב׳", "ג׳", "ד׳", "ה׳", "ו׳", "ש׳"]),
    ("hu", ["V", "H", "K", "Sze", "Cs", "P", "Szo"]),
    ("it", ["dom", "lun", "mar", "mer", "gio", "ven", "sab"]),
    ("ja", ["日", "月", "火", "水", "木", "金", "土"]),
    ("ko", ["일", "월", "화", "수", "목", "금", "토"]),
    ("nl", ["zo", "ma", "di", "wo", "do", "vr", "za"]),
    (
        "no",
        ["søn.", "man.", "tir.", "ons.", "tor.", "fre.", "lør."],
    ),
    ("pl", ["nie", "pon", "wto", "śro", "czw", "pią", "sob"]),
    (
        "pt",
        ["dom.", "seg.", "ter.", "qua.", "qui.", "sex.", "sáb."],
    ),
    (
        "pt-pt",
        ["dom.", "seg.", "ter.", "qua.", "qui.", "sex.", "sáb."],
    ),
    (
        "ro",
        ["dum.", "lun.", "mar.", "mie.", "joi", "vin.", "sâm."],
    ),
    ("ru", ["вс", "пн", "вт", "ср", "чт", "пт", "сб"]),
    ("sr", ["нед", "пон", "уто", "сре", "чет", "пет", "суб"]),
    ("sv", ["sön", "mån", "tis", "ons", "tors", "fre", "lör"]),
    ("tr", ["Paz", "Pzt", "Sal", "Çar", "Per", "Cum", "Cmt"]),
    ("uk", ["нд", "пн", "вт", "ср", "чт", "пт", "сб"]),
    ("vi", ["CN", "T2", "T3", "T4", "T5", "T6", "T7"]),
    (
        "zh",
        ["周日", "周一", "周二", "周三", "周四", "周五", "周六"],
    ),
    (
        "zh-tw",
        ["週日", "週一", "週二", "週三", "週四", "週五", "週六"],
    ),
];

pub(super) fn weekday_header_names(locale: &str) -> [String; 7] {
    let extension = locale.match_indices('-').find_map(|(index, _)| {
        (locale[index + 1..].split('-').next()?.len() == 1).then_some(index)
    });
    let base = &locale[..extension.unwrap_or(locale.len())];
    let language = base.split('-').next().unwrap_or(base);
    let lookup = |key| {
        GENERATED
            .iter()
            .find(|(tag, _)| *tag == key)
            .map(|(_, names)| *names)
    };
    if let Some(names) = lookup(base).or_else(|| lookup(language)) {
        return names.map(str::to_owned);
    }
    if language == "en" {
        return ENGLISH.map(str::to_owned);
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(names) = intl_weekday_names(locale) {
        return names;
    }
    ENGLISH.map(str::to_owned)
}

#[cfg(target_arch = "wasm32")]
fn intl_weekday_names(locale: &str) -> Option<[String; 7]> {
    let locale = Locale::new(locale).ok()?;
    let intl = Reflect::get(global().as_ref(), &JsValue::from_str("Intl")).ok()?;
    let constructor = Reflect::get(&intl, &JsValue::from_str("DateTimeFormat"))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let base_name = JsValue::from(locale.base_name());
    let abbreviated = weekday_formatter(&constructor, &base_name, "short")?;
    let resolved = Reflect::get(
        abbreviated.resolved_options().as_ref(),
        &JsValue::from_str("locale"),
    )
    .ok()?
    .as_string()?;
    // Intl otherwise silently formats unsupported locales in the host language.
    if Locale::new(&resolved).ok()?.language() != locale.language() {
        return None;
    }
    let segmenter = Reflect::get(&intl, &JsValue::from_str("Segmenter")).ok()?;
    let segmenter = if let Ok(constructor) = segmenter.dyn_into::<Function>() {
        let options = intl_options(&[("granularity", "grapheme")])?;
        let args = [JsValue::UNDEFINED, options.into()]
            .into_iter()
            .collect::<Array>();
        Some(
            Reflect::construct(&constructor, &args)
                .ok()?
                .unchecked_into::<Segmenter>(),
        )
    } else {
        None
    };
    let short = format_weekdays(&abbreviated)?;
    for name in &short {
        let count = match &segmenter {
            Some(segmenter) => try_iter(segmenter.segment(name).as_ref())
                .ok()??
                .take(5)
                .try_fold(0, |count, part| part.map(|_| count + 1))
                .ok()?,
            None => name.chars().take(5).count(),
        };
        if count > 4 {
            return format_weekdays(&weekday_formatter(&constructor, &base_name, "narrow")?);
        }
    }
    Some(short)
}

#[cfg(target_arch = "wasm32")]
fn weekday_formatter(
    constructor: &Function,
    base_name: &JsValue,
    width: &str,
) -> Option<DateTimeFormat> {
    let options = intl_options(&[
        ("weekday", width),
        ("timeZone", "UTC"),
        ("calendar", "gregory"),
    ])?;
    let args = [base_name.clone(), options.into()]
        .into_iter()
        .collect::<Array>();
    Reflect::construct(constructor, &args)
        .ok()
        .map(JsCast::unchecked_into)
}

#[cfg(target_arch = "wasm32")]
fn intl_options(fields: &[(&str, &str)]) -> Option<Object> {
    let options = Object::new();
    for &(name, value) in fields {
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
    Some(options)
}

#[cfg(target_arch = "wasm32")]
fn format_weekdays(formatter: &DateTimeFormat) -> Option<[String; 7]> {
    const MILLIS_PER_DAY: u32 = 86_400_000;
    let format = formatter.format();
    let mut names: [String; 7] = Default::default();
    for (weekday, name) in (0..7).zip(&mut names) {
        // Anchor the labels at Sunday 1970-01-04, regardless of the local zone.
        let millis = (3 + weekday) * MILLIS_PER_DAY;
        let value = Reflect::apply(
            &format,
            &JsValue::UNDEFINED,
            &Array::of1(&JsValue::from(millis)),
        )
        .ok()?;
        *name = value.as_string()?;
    }
    Some(names)
}
