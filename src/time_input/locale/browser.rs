use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Object, Reflect};

use super::BrowserClock;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Intl, js_name = DateTimeFormat)]
    type DateFormat;
    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = DateTimeFormat)]
    fn new(locale: &str, options: &Object) -> Result<DateFormat, JsValue>;
    #[wasm_bindgen(method, catch, js_name = resolvedOptions)]
    fn resolved_options(this: &DateFormat) -> Result<Object, JsValue>;
    #[wasm_bindgen(method, catch, js_name = formatToParts)]
    fn parts(this: &DateFormat, timestamp: f64) -> Result<Array, JsValue>;
    #[wasm_bindgen(method, catch, structural, js_name = format)]
    fn text(this: &DateFormat, timestamp: f64) -> Result<String, JsValue>;

    #[wasm_bindgen(js_namespace = Intl, js_name = NumberFormat)]
    type NumberFormat;
    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = NumberFormat)]
    fn new(locale: &str) -> Result<NumberFormat, JsValue>;
    #[wasm_bindgen(method, catch, structural, js_name = format)]
    fn digit(this: &NumberFormat, value: u32) -> Result<String, JsValue>;

    #[wasm_bindgen(js_namespace = Intl, js_name = Locale)]
    type LocaleTag;
    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = Locale)]
    fn new(locale: &str, options: &Object) -> Result<LocaleTag, JsValue>;
    #[wasm_bindgen(method, catch, js_name = toString)]
    fn name(this: &LocaleTag) -> Result<String, JsValue>;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HourCycle {
    Twelve,
    TwentyFour,
}

struct Part {
    kind: String,
    value: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PeriodMeaning {
    Am,
    Pm,
    Ambiguous,
}

fn option(options: &Object, name: &str, value: &str) -> Result<(), JsValue> {
    Reflect::set(options, &JsValue::from_str(name), &JsValue::from_str(value))?;
    Ok(())
}

fn property(object: &JsValue, name: &str) -> Result<String, JsValue> {
    Reflect::get(object, &JsValue::from_str(name))?
        .as_string()
        .ok_or_else(|| JsValue::from_str("Intl returned a non-string clock property"))
}

fn formatter(locale: &str, cycle: HourCycle, seconds: bool) -> Result<DateFormat, JsValue> {
    let options = Object::new();
    option(&options, "timeZone", "UTC")?;
    option(&options, "minute", "2-digit")?;
    option(
        &options,
        "hour",
        if cycle == HourCycle::Twelve {
            "numeric"
        } else {
            "2-digit"
        },
    )?;
    option(
        &options,
        "hourCycle",
        if cycle == HourCycle::Twelve {
            "h12"
        } else {
            "h23"
        },
    )?;
    if seconds {
        option(&options, "second", "2-digit")?;
    }
    DateFormat::new(locale, &options)
}

fn sample(hour: u32) -> f64 {
    // 2000-01-01 UTC, with the same minute/second sample for every hour.
    946_684_800_000.0 + f64::from(hour) * 3_600_000.0 + 1_805_000.0
}

fn parts(formatter: &DateFormat, hour: u32) -> Result<Vec<Part>, JsValue> {
    formatter
        .parts(sample(hour))?
        .iter()
        .map(|part| {
            Ok(Part {
                kind: property(&part, "type")?,
                value: property(&part, "value")?,
            })
        })
        .collect()
}

fn clean(value: &str) -> String {
    value
        .chars()
        .filter_map(|ch| match ch {
            '\u{00a0}' | '\u{2007}' | '\u{202f}' => Some(' '),
            '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2066}'..='\u{2069}' | '\u{feff}' => None,
            _ => Some(ch),
        })
        .collect()
}

fn insert_word(words: &mut Vec<String>, word: String) {
    if !words.contains(&word) {
        words.push(word);
    }
}

fn template(
    parts: &[Part],
    seconds: bool,
    separators: &mut Vec<String>,
    edges: &mut Vec<String>,
) -> String {
    let first = parts.iter().position(|part| part.kind == "hour");
    let last = parts
        .iter()
        .position(|part| part.kind == if seconds { "second" } else { "minute" });
    for (index, part) in parts.iter().enumerate() {
        let word = clean(&part.value).to_lowercase().trim().to_owned();
        if part.kind == "literal" && !word.is_empty() && word != ":" {
            if first.is_some_and(|first| index > first) && last.is_some_and(|last| index < last) {
                insert_word(separators, word);
            } else {
                insert_word(edges, word);
            }
        }
    }
    let text = parts
        .iter()
        .map(|part| match part.kind.as_str() {
            "hour" => "{",
            "minute" => "|",
            "second" => "}",
            _ => part.value.as_str(),
        })
        .collect::<String>();
    clean(&text)
}

pub(super) fn read_clock(requested: &str) -> Result<BrowserClock, JsValue> {
    let locale = if DateFormat::new(requested, &Object::new()).is_ok() {
        requested
    } else {
        "en-US"
    };
    let natural_options = Object::new();
    option(&natural_options, "hour", "numeric")?;
    option(&natural_options, "timeZone", "UTC")?;
    let natural = DateFormat::new(locale, &natural_options)?;
    let resolved = natural.resolved_options()?;
    let hour_cycle = Reflect::get(&resolved, &JsValue::from_str("hourCycle"))?.as_string();
    let is_twelve_hour = matches!(hour_cycle.as_deref(), Some("h11" | "h12"))
        || parts(&natural, 14)?
            .iter()
            .any(|part| part.kind == "dayPeriod");
    let digits_format = NumberFormat::new(locale)?;
    let digits = (0..10)
        .map(|digit| digits_format.digit(digit))
        .collect::<Result<Vec<_>, _>>()?;
    let twelve = formatter(locale, HourCycle::Twelve, false)?;
    let twelve_locale = if twelve.text(sample(2))? == twelve.text(sample(14))? {
        let options = Object::new();
        let numbering = property(resolved.as_ref(), "numberingSystem")?;
        option(&options, "numberingSystem", &numbering)?;
        LocaleTag::new("en", &options)?.name()?
    } else {
        locale.to_owned()
    };
    let mut separators = Vec::new();
    let mut edges = Vec::new();
    let mut templates = Vec::with_capacity(50);
    for cycle in [HourCycle::TwentyFour, HourCycle::Twelve] {
        for seconds in [false, true] {
            let format = formatter(
                if cycle == HourCycle::Twelve {
                    &twelve_locale
                } else {
                    locale
                },
                cycle,
                seconds,
            )?;
            let hours = if cycle == HourCycle::Twelve { 24 } else { 1 };
            for hour in 0..hours {
                templates.push(template(
                    &parts(&format, hour)?,
                    seconds,
                    &mut separators,
                    &mut edges,
                ));
            }
        }
    }
    let format = formatter(&twelve_locale, HourCycle::Twelve, false)?;
    let mut periods: Vec<(String, PeriodMeaning)> = Vec::new();
    for hour in 0..24 {
        let Some(part) = parts(&format, hour)?
            .into_iter()
            .find(|part| part.kind == "dayPeriod")
        else {
            continue;
        };
        let word = clean(&part.value).to_lowercase().trim().to_owned();
        if word.is_empty() {
            continue;
        }
        let meaning = if hour >= 12 {
            PeriodMeaning::Pm
        } else {
            PeriodMeaning::Am
        };
        if let Some((_, previous)) = periods.iter_mut().find(|(previous, _)| previous == &word) {
            if *previous != meaning {
                *previous = PeriodMeaning::Ambiguous;
            }
        } else {
            periods.push((word, meaning));
        }
    }
    let mut periods = periods
        .into_iter()
        .filter_map(|(word, meaning)| match meaning {
            PeriodMeaning::Am => Some((word, false)),
            PeriodMeaning::Pm => Some((word, true)),
            PeriodMeaning::Ambiguous => None,
        })
        .collect::<Vec<_>>();
    // JavaScript string lengths count UTF-16 units; retain that source ordering.
    periods.sort_by_key(|(word, _)| std::cmp::Reverse(word.encode_utf16().count()));
    separators.sort_by_key(|word| std::cmp::Reverse(word.encode_utf16().count()));
    edges.sort_by_key(|word| std::cmp::Reverse(word.encode_utf16().count()));
    Ok((
        is_twelve_hour,
        digits,
        templates,
        periods,
        separators,
        edges,
    ))
}
