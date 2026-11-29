#[cfg(target_arch = "wasm32")]
use super::native::normalize_number_text;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct NumberSymbols {
    pub(super) group: char,
    pub(super) decimal: char,
    pub(super) primary: usize,
    pub(super) secondary: usize,
}

impl Default for NumberSymbols {
    fn default() -> Self {
        Self {
            group: ',',
            decimal: '.',
            primary: 3,
            secondary: 3,
        }
    }
}

impl NumberSymbols {
    pub(super) fn editable(self, value: f64) -> String {
        value.to_string().replace('.', &self.decimal.to_string())
    }
}

fn digits(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

fn read_under(
    core: &str,
    group: char,
    decimal: char,
    primary: usize,
    secondary: usize,
) -> Option<String> {
    let (whole, fraction) = core
        .split_once(decimal)
        .map_or((core, None), |(whole, fraction)| (whole, Some(fraction)));
    if fraction.is_some_and(|part| !digits(part)) {
        return None;
    }
    let mut chunks = whole.split(group);
    let first = chunks.next()?;
    let whole = if let Some(last) = chunks.next_back() {
        if first.is_empty()
            || first.len() > secondary
            || !digits(first)
            || last.len() != primary
            || !digits(last)
            || !chunks.all(|part| part.len() == secondary && digits(part))
        {
            return None;
        }
        whole.replace(group, "")
    } else if digits(whole) {
        whole.to_owned()
    } else {
        return None;
    };
    if whole.is_empty() && fraction.is_none_or(str::is_empty) {
        return None;
    }
    Some(match fraction {
        Some(part) => format!("{whole}.{part}"),
        None => whole,
    })
}

fn read_number(core: &str, symbols: NumberSymbols) -> Option<String> {
    let locale = read_under(
        core,
        symbols.group,
        symbols.decimal,
        symbols.primary,
        symbols.secondary,
    );
    // A machine decimal is the fallback only when the locale cannot read it.
    if let Some(plain) = locale.or_else(|| read_under(core, '\0', '.', 3, 3)) {
        return Some(plain);
    }
    let mut separators = Vec::new();
    for ch in core.chars().filter(|ch| !ch.is_ascii_digit()) {
        if !separators.contains(&ch) {
            separators.push(ch);
        }
    }
    if separators.len() > 2 {
        return None;
    }
    separators.iter().find_map(|&group| {
        let is_group_only = matches!(group, ' ' | '\'' | '’');
        if !is_group_only && core.matches(group).count() < 2 {
            return None;
        }
        let decimal = separators
            .iter()
            .copied()
            .find(|&ch| ch != group)
            .unwrap_or('\0');
        read_under(core, group, decimal, 3, 3)
    })
}

fn strip_currency(text: &str) -> &str {
    let text = text.trim().strip_prefix('$').unwrap_or(text.trim()).trim();
    text.strip_suffix('$').unwrap_or(text).trim()
}

pub(super) fn parse_number(text: &str, symbols: NumberSymbols) -> Option<f64> {
    #[cfg(target_arch = "wasm32")]
    let normalized = normalize_number_text(text);
    #[cfg(not(target_arch = "wasm32"))]
    let normalized = text;
    let normalized: String = normalized
        .chars()
        .filter_map(|ch| match ch {
            '\u{061c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{feff}' => None,
            '−' | '‒' | '–' => Some('-'),
            '€' | '£' | '¥' | '₹' | '₩' => Some('$'),
            _ if ch.is_whitespace() => Some(' '),
            _ => Some(ch),
        })
        .collect();
    let normalized = normalized.trim();
    let accounting = normalized
        .strip_prefix('(')
        .and_then(|text| text.strip_suffix(')'));
    let text = strip_currency(accounting.unwrap_or(normalized));
    let sign = |ch| matches!(ch, '+' | '-');
    let (text, prefix) = if text.starts_with(sign) {
        (&text[1..], text.chars().next())
    } else if text.ends_with(sign) {
        (&text[..text.len() - 1], text.chars().next_back())
    } else {
        (text, None)
    };
    if accounting.is_some() && prefix.is_some() {
        return None;
    }
    let text = strip_currency(text);
    let (core, exponent) = text
        .split_once(['e', 'E'])
        .map_or((text, None), |(core, exponent)| {
            (core, Some(exponent.trim()))
        });
    let core = core.trim();
    if !core
        .chars()
        .all(|ch| ch.is_ascii_digit() || matches!(ch, ',' | '.' | '\'' | ' ' | '’' | '٫' | '٬'))
    {
        return None;
    }
    let mut plain = read_number(core, symbols)?;
    if let Some(exponent) = exponent {
        plain.push('e');
        plain.push_str(exponent);
    }
    let magnitude: f64 = plain.parse().ok()?;
    if !magnitude.is_finite() {
        return None;
    }
    Some(
        if magnitude != 0.0 && (accounting.is_some() || prefix == Some('-')) {
            -magnitude
        } else {
            magnitude
        },
    )
}
