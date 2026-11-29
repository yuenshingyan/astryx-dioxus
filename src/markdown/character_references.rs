// Adapted from Astryx Markdown/characterReferences.ts. See THIRD_PARTY_NOTICES.md.

use std::collections::HashMap;
use std::sync::LazyLock;

static NAMED: LazyLock<HashMap<&'static str, String>> = LazyLock::new(|| {
    include_str!("named_references.txt")
        .split_ascii_whitespace()
        .filter_map(|entry| {
            let (name, points) = entry.split_once('=')?;
            let value = points
                .split(',')
                .filter_map(|hex| char::from_u32(u32::from_str_radix(hex, 16).ok()?))
                .collect();
            Some((name, value))
        })
        .collect()
});

pub(super) fn reference(source: &str) -> Option<(String, usize)> {
    let name = source.strip_prefix('&')?;
    let end = name.bytes().take(33).position(|byte| byte == b';')?;
    let name = &name[..end];
    let value = if let Some(number) = name.strip_prefix('#') {
        let point = if let Some(hex) = number.strip_prefix(['x', 'X']) {
            if hex.len() > 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            u32::from_str_radix(hex, 16).ok()?
        } else {
            if number.len() > 7 || !number.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            number.parse().ok()?
        };
        char::from_u32(point)
            .filter(|&c| c != '\0')
            .unwrap_or('\u{fffd}')
            .to_string()
    } else {
        NAMED.get(name)?.clone()
    };
    Some((value, end + 2))
}

/// Decodes named, decimal and hexadecimal character references that end in `;`.
/// Unknown references stay literal; invalid Unicode values become `�`. Pass only
/// the text you intend to decode, excluding code and backslash-escaped references.
pub fn decode_markdown_character_references(source: &str) -> String {
    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    for (start, _) in source.match_indices('&') {
        if start >= cursor
            && let Some((value, len)) = reference(&source[start..])
        {
            output.push_str(&source[cursor..start]);
            output.push_str(&value);
            cursor = start + len;
        }
    }
    output.push_str(&source[cursor..]);
    output
}

pub(super) fn decode_literal(mut source: &str) -> String {
    let mut output = String::new();
    while let Some(character) = source.chars().next() {
        if let Some((value, length)) = reference(source) {
            output.push_str(&value);
            source = &source[length..];
        } else if character == '\\'
            && source
                .as_bytes()
                .get(1)
                .is_some_and(u8::is_ascii_punctuation)
        {
            output.push(char::from(source.as_bytes()[1]));
            source = &source[2..];
        } else {
            output.push(character);
            source = &source[character.len_utf8()..];
        }
    }
    output
}
