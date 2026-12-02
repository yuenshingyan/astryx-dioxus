mod intl;

use super::use_translator::{TranslationValue, TranslationValues};

pub(super) fn format(
    message: &str,
    locale: &str,
    values: &TranslationValues<'_>,
) -> Option<String> {
    let mut parser = Parser(message);
    let parts = parser.message(0, false)?;
    let mut output = String::new();
    render(&parts, locale, values, None, &mut output)?;
    Some(output)
}

enum Part<'a> {
    Text(String),
    Pound,
    Argument(&'a str, Format<'a>),
}

enum Format<'a> {
    Default,
    Number(&'a str),
    DateTime {
        is_time: bool,
        style: &'a str,
    },
    Choice {
        kind: ChoiceKind,
        arms: Vec<Arm<'a>>,
    },
}

enum ChoiceKind {
    Select,
    Plural { is_ordinal: bool, offset: f64 },
}

type Arm<'a> = (&'a str, Vec<Part<'a>>);

struct Parser<'a>(&'a str);

impl<'a> Parser<'a> {
    fn message(&mut self, depth: u8, is_plural: bool) -> Option<Vec<Part<'a>>> {
        // Catalog patterns are caller-supplied; put a bound on recursive nesting.
        if depth > 32 {
            return None;
        }
        let mut parts = Vec::new();
        let mut text = String::new();
        while let Some(ch) = self.0.chars().next() {
            if ch == '}' {
                if depth == 0 {
                    return None;
                }
                break;
            }
            self.0 = &self.0[ch.len_utf8()..];
            match ch {
                '{' | '#' if ch == '{' || is_plural => {
                    if !text.is_empty() {
                        parts.push(Part::Text(std::mem::take(&mut text)));
                    }
                    parts.push(if ch == '{' {
                        self.argument(depth, is_plural)?
                    } else {
                        Part::Pound
                    });
                }
                '\'' => self.apostrophe(&mut text, is_plural),
                _ => text.push(ch),
            }
        }
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        Some(parts)
    }

    fn apostrophe(&mut self, text: &mut String, is_plural: bool) {
        if let Some(rest) = self.0.strip_prefix('\'') {
            self.0 = rest;
            text.push('\'');
        } else if self.0.starts_with(['{', '}']) || (is_plural && self.0.starts_with('#')) {
            while let Some((literal, rest)) = self.0.split_once('\'') {
                text.push_str(literal);
                self.0 = rest;
                let Some(escaped) = rest.strip_prefix('\'') else {
                    return;
                };
                text.push('\'');
                self.0 = escaped;
            }
            text.push_str(self.0);
            self.0 = "";
        } else {
            text.push('\'');
        }
    }

    fn field(&mut self, delimiters: &[char]) -> Option<&'a str> {
        let end = self.0.find(delimiters)?;
        let (field, rest) = self.0.split_at(end);
        self.0 = rest;
        Some(field.trim())
    }

    fn consume(&mut self, delimiter: char) -> Option<()> {
        self.0 = self.0.trim_start().strip_prefix(delimiter)?;
        Some(())
    }

    fn argument(&mut self, depth: u8, is_plural: bool) -> Option<Part<'a>> {
        let name = self.field(&[',', '}', '{'])?;
        if name.is_empty() || name.contains(char::is_whitespace) {
            return None;
        }
        if self.consume('}').is_some() {
            return Some(Part::Argument(name, Format::Default));
        }
        self.consume(',')?;
        let kind = self.field(&[',', '}', '{'])?;
        let format = match kind {
            "number" | "date" | "time" => {
                let style = if self.consume(',').is_some() {
                    self.field(&['}', '{'])?
                } else {
                    ""
                };
                match kind {
                    "number" => Format::Number(style),
                    _ => Format::DateTime {
                        is_time: kind == "time",
                        style,
                    },
                }
            }
            "select" | "plural" | "selectordinal" => {
                self.consume(',')?;
                self.0 = self.0.trim_start();
                let kind = if kind == "select" {
                    ChoiceKind::Select
                } else {
                    let mut offset = 0.0;
                    if let Some(rest) = self.0.strip_prefix("offset:") {
                        let rest = rest.trim_start();
                        let end = rest.find(|ch: char| !ch.is_ascii_digit())?;
                        offset = rest[..end].parse::<f64>().ok()?;
                        self.0 = &rest[end..];
                    }
                    ChoiceKind::Plural {
                        is_ordinal: kind == "selectordinal",
                        offset,
                    }
                };
                let has_pound = is_plural || matches!(kind, ChoiceKind::Plural { .. });
                let arms = self.arms(depth, has_pound)?;
                Format::Choice { kind, arms }
            }
            _ => return None,
        };
        self.consume('}')?;
        Some(Part::Argument(name, format))
    }

    fn arms(&mut self, depth: u8, is_plural: bool) -> Option<Vec<Arm<'a>>> {
        let mut arms: Vec<Arm<'a>> = Vec::new();
        while !self.0.trim_start().starts_with('}') {
            let selector = self.field(&['{', '}'])?;
            if selector.is_empty()
                || selector.contains(char::is_whitespace)
                || arms.iter().any(|(key, _)| *key == selector)
            {
                return None;
            }
            self.consume('{')?;
            let message = self.message(depth + 1, is_plural)?;
            self.consume('}')?;
            arms.push((selector, message));
        }
        arms.iter()
            .any(|(selector, _)| *selector == "other")
            .then_some(arms)
    }
}

fn render(
    parts: &[Part<'_>],
    locale: &str,
    values: &TranslationValues<'_>,
    pound: Option<f64>,
    output: &mut String,
) -> Option<()> {
    for part in parts {
        match part {
            Part::Text(text) => output.push_str(text),
            Part::Pound => output.push_str(&intl::number(locale, pound?, "")?),
            Part::Argument(name, format) => match (format, *values.get(name)?) {
                (Format::Default, TranslationValue::String(text)) => output.push_str(text),
                (Format::Default, TranslationValue::Number(value)) => {
                    output.push_str(&value.to_string())
                }
                (Format::Number(style), TranslationValue::Number(value)) => {
                    output.push_str(&intl::number(locale, value, style)?);
                }
                (Format::Default, TranslationValue::Date(value)) => {
                    output.push_str(&intl::date_time(locale, value, false, "")?);
                }
                (Format::DateTime { is_time, style }, TranslationValue::Date(value)) => {
                    output.push_str(&intl::date_time(locale, value, *is_time, style)?);
                }
                (Format::Choice { kind, arms }, value) => {
                    let (selected, pound) = select_arm(kind, arms, locale, value, pound)?;
                    render(selected, locale, values, pound, output)?;
                }
                _ => return None,
            },
        }
    }
    Some(())
}

fn select_arm<'parts, 'message>(
    kind: &ChoiceKind,
    arms: &'parts [Arm<'message>],
    locale: &str,
    value: TranslationValue<'_>,
    pound: Option<f64>,
) -> Option<(&'parts [Part<'message>], Option<f64>)> {
    let find = |selector: &str| arms.iter().find(|(key, _)| *key == selector);
    let (arm, pound) = match (kind, value) {
        (ChoiceKind::Select, TranslationValue::String(selector)) => (find(selector), pound),
        (ChoiceKind::Select, TranslationValue::Number(selector)) => {
            (find(&selector.to_string()), pound)
        }
        (ChoiceKind::Plural { is_ordinal, offset }, TranslationValue::Number(value)) => {
            let pound = value - offset;
            let exact = arms.iter().find(|(key, _)| {
                key.strip_prefix('=')
                    .and_then(|number| number.parse::<f64>().ok())
                    == Some(value)
            });
            let arm = exact.or_else(|| find(&intl::plural(locale, pound, *is_ordinal)?));
            (arm, Some(pound))
        }
        _ => return None,
    };
    Some((&arm.or_else(|| find("other"))?.1, pound))
}
