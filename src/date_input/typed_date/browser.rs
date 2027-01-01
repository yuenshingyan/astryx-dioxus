use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen, throw_val};
use web_sys::js_sys::{Array, Date, JsString, Object, Reflect, RegExp};

use super::DateInputFormat;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = JsString, js_name = String)]
    type LocaleString;
    #[wasm_bindgen(method, structural, catch, js_name = toLocaleLowerCase)]
    fn lower_case(this: &LocaleString, locale: &JsValue) -> Result<JsString, JsValue>;

    #[wasm_bindgen(js_namespace = Intl, js_name = DateTimeFormat)]
    type DateFormat;
    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = DateTimeFormat)]
    fn new(locale: &str, options: &Object) -> Result<DateFormat, JsValue>;
    #[wasm_bindgen(method, catch, js_name = formatToParts)]
    fn parts(this: &DateFormat, timestamp: f64) -> Result<Array, JsValue>;
    #[wasm_bindgen(method, catch, structural, js_name = format)]
    fn text(this: &DateFormat, timestamp: f64) -> Result<String, JsValue>;
}

#[derive(Clone, Copy)]
enum Style {
    Numeric,
    Short,
    Long,
    Weekday,
}

#[derive(Clone, Copy)]
enum Field {
    Year,
    Month,
    Day,
}

struct Part {
    kind: String,
    value: String,
}

struct Pattern {
    matcher: RegExp,
    fields: Vec<Field>,
    month_names: Vec<(String, String)>,
}

struct Lexicon {
    locale: String,
    patterns: Vec<Pattern>,
}

thread_local! {
    static LEXICON: RefCell<Option<Rc<Lexicon>>> = const { RefCell::new(None) };
}

fn formatter(locale: &str, style: Style) -> Result<DateFormat, JsValue> {
    let options = Object::new();
    let month = match style {
        Style::Numeric => "numeric",
        Style::Short | Style::Weekday => "short",
        Style::Long => "long",
    };
    for (name, value) in [
        ("calendar", "gregory"),
        ("timeZone", "UTC"),
        ("year", "numeric"),
        ("day", "numeric"),
        ("month", month),
    ] {
        Reflect::set(&options, &name.into(), &value.into())?;
    }
    if matches!(style, Style::Weekday) {
        Reflect::set(&options, &"weekday".into(), &"short".into())?;
    }
    DateFormat::new(locale, &options)
}

fn property(part: &JsValue, key: &str) -> Result<String, JsValue> {
    Reflect::get(part, &key.into())?
        .as_string()
        .ok_or_else(|| JsValue::from_str("Intl returned a non-string date property"))
}

fn parts(formatter: &DateFormat, timestamp: f64) -> Result<Vec<Part>, JsValue> {
    formatter
        .parts(timestamp)?
        .iter()
        .map(|value| {
            Ok(Part {
                kind: property(&value, "type")?,
                value: property(&value, "value")?,
            })
        })
        .collect()
}

pub(super) fn format_locale_date(
    iso: &str,
    locale: &str,
    format: DateInputFormat,
) -> Option<String> {
    let style = match format {
        DateInputFormat::Date => Style::Short,
        DateInputFormat::DateLong => Style::Long,
        DateInputFormat::DateWeekday => Style::Weekday,
        _ => return None,
    };
    let timestamp = Date::parse(&format!("{iso}T00:00:00Z"));
    formatter(locale, style)
        .ok()?
        .text(timestamp)
        .ok()
        .filter(|text| !text.is_empty())
}

struct Normalizer {
    bidi: RegExp,
    decimal: RegExp,
    whitespace: RegExp,
}

impl Normalizer {
    fn new() -> Self {
        Self {
            bidi: RegExp::new(r"\p{Bidi_Control}", "gu"),
            decimal: RegExp::new(r"^\p{Decimal_Number}$", "u"),
            whitespace: RegExp::new(r"\s+", "gu"),
        }
    }

    fn entry(&self, text: &str, locale: Option<&str>) -> Result<String, JsValue> {
        let locale = locale.map_or(JsValue::UNDEFINED, JsValue::from_str);
        let text = JsString::from(text).normalize("NFC");
        let text = text.unchecked_ref::<LocaleString>().lower_case(&locale)?;
        let text = text.replace_by_pattern(&self.bidi, "");
        let mut digit = [0; 4];
        let text = String::from(text)
            .chars()
            .map(|ch| {
                if ch.is_ascii() || !self.decimal.test(ch.encode_utf8(&mut digit)) {
                    return ch;
                }
                // Intl can output any Unicode decimal set, including adjacent
                // sets. A contiguous run begins at zero and repeats every ten.
                let code = u32::from(ch);
                let mut start = code;
                while let Some(previous) = char::from_u32(start - 1) {
                    if !self.decimal.test(previous.encode_utf8(&mut digit)) {
                        break;
                    }
                    start -= 1;
                }
                char::from(b'0' + ((code - start) % 10) as u8)
            })
            .collect::<String>();
        Ok(String::from(
            JsString::from(text.as_str())
                .replace_by_pattern(&self.whitespace, " ")
                .trim(),
        ))
    }

    fn literal(&self, text: &str, locale: &str) -> Result<String, JsValue> {
        let text = JsString::from(text)
            .replace_by_pattern(&self.bidi, "")
            .replace_by_pattern(&self.whitespace, " ");
        text.unchecked_ref::<LocaleString>()
            .lower_case(&JsValue::from_str(locale))
            .map(String::from)
    }
}

fn escape_regex(text: &str) -> String {
    let mut escaped = String::new();
    for ch in text.chars() {
        if matches!(
            ch,
            '.' | '*' | '+' | '?' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\\'
        ) {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

impl Pattern {
    fn build(locale: &str, style: Style, normalizer: &Normalizer) -> Result<Self, JsValue> {
        let format = formatter(locale, style)?;
        let sample = Date::parse("2006-11-23T00:00:00Z");
        let mut month_names: Vec<(String, String)> = Vec::new();
        if !matches!(style, Style::Numeric) {
            for month in 1..=12 {
                let sample = Date::parse(&format!("2006-{month:02}-23T00:00:00Z"));
                let name = parts(&format, sample)?
                    .into_iter()
                    .find(|part| part.kind == "month")
                    .ok_or_else(|| JsValue::from_str("Intl returned no Gregorian month"))?;
                let name = normalizer.entry(&name.value, Some(locale))?;
                if let Some((_, value)) = month_names.iter_mut().find(|(key, _)| *key == name) {
                    *value = month.to_string();
                } else {
                    month_names.push((name, month.to_string()));
                }
            }
        }
        let mut fields = Vec::new();
        let mut pattern = "^".to_owned();
        for part in parts(&format, sample)? {
            match part.kind.as_str() {
                "year" => {
                    fields.push(Field::Year);
                    pattern.push_str("([0-9]+)");
                }
                "day" => {
                    fields.push(Field::Day);
                    pattern.push_str("([0-9]+)");
                }
                "month" => {
                    fields.push(Field::Month);
                    if month_names.is_empty() {
                        pattern.push_str("([0-9]+)");
                    } else {
                        pattern.push('(');
                        pattern.push_str(
                            &month_names
                                .iter()
                                .map(|(name, _)| escape_regex(name))
                                .collect::<Vec<_>>()
                                .join("|"),
                        );
                        pattern.push(')');
                    }
                }
                "weekday" => pattern.push_str(r"[\p{L}\p{M}.]+"),
                _ => pattern.push_str(&escape_regex(&normalizer.literal(&part.value, locale)?)),
            }
        }
        pattern.push('$');
        Ok(Self {
            matcher: RegExp::new(&pattern, "u"),
            fields,
            month_names,
        })
    }

    fn canonical(&self, captures: &Array<JsString>, use_month_names: bool) -> Option<String> {
        let mut year = None;
        let mut month = None;
        let mut day = None;
        for (i, field) in self.fields.iter().enumerate() {
            let value = captures.get((i + 1) as u32).as_string()?;
            match field {
                Field::Year => year = Some(value),
                Field::Month => {
                    month = Some(if use_month_names {
                        self.month_names
                            .iter()
                            .find(|(name, _)| *name == value)
                            .map_or(value, |(_, month)| month.clone())
                    } else {
                        value
                    });
                }
                Field::Day => day = Some(value),
            }
        }
        let day = day?;
        // An unfinished final day must reach the Gregorian parser unpadded.
        let prefix = if day.len() == 1 && !matches!(self.fields.last(), Some(Field::Day)) {
            "0"
        } else {
            ""
        };
        Some(format!("{}-{}-{prefix}{day}", year?, month?))
    }
}

pub(super) fn canonical_date_entry(text: &str, locale: &str) -> String {
    let normalizer = Normalizer::new();
    let normalized = match normalizer.entry(text, None) {
        Ok(normalized) => normalized,
        Err(error) => throw_val(error),
    };
    if RegExp::new(r"^\d{4}-\d{1,2}-\d{1,2}$", "").test(&normalized) {
        return normalized;
    }
    let cached = LEXICON.with_borrow(|current| {
        current
            .as_ref()
            .filter(|entry| entry.locale == locale)
            .cloned()
    });
    let localized = (|| {
        let lexicon = if let Some(cached) = cached {
            cached
        } else {
            // Native Intl calls can re-enter application code. Do not retain a
            // RefCell borrow while constructing or consulting a locale lexicon.
            let patterns = [Style::Numeric, Style::Short, Style::Long, Style::Weekday]
                .into_iter()
                .map(|style| Pattern::build(locale, style, &normalizer))
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            let next = Rc::new(Lexicon {
                locale: locale.to_owned(),
                patterns,
            });
            LEXICON.with_borrow_mut(|current| *current = Some(next.clone()));
            next
        };
        let patterns = &lexicon.patterns;
        let entry = normalizer.entry(text, Some(locale)).ok()?;
        for pattern in patterns {
            if let Some(captures) = pattern.matcher.exec(&entry)
                && let Some(canonical) = pattern.canonical(&captures, true)
            {
                return Some(canonical);
            }
        }
        let numeric = RegExp::new(r"^(\d+)[ /.\-]+(\d+)[ /.\-]+(\d+)$", "");
        patterns.first()?.canonical(&numeric.exec(&entry)?, false)
    })();
    localized.unwrap_or(normalized)
}
