pub(super) type LetterOrNumber = fn(u16) -> bool;

pub(super) fn next_boundary(
    text: &[u16],
    offset: usize,
    classify: LetterOrNumber,
) -> Option<usize> {
    let start = after_space(text, offset);
    if start == text.len() {
        return None;
    }
    let mut index = start;
    if is_block_start(text, start) {
        if text[start..].starts_with(&[96; 3]) || text[start..].starts_with(&[126; 3]) {
            return fence_end(text, start);
        }
        while let Some(end) = block_prefix_end(text, index) {
            index = end;
        }
    }
    while let Some(&unit) = text.get(index) {
        if is_space(unit) {
            return Some(after_space(text, index));
        }
        index = match ascii_at(text, index) {
            Some(b'\\') => index + 2,
            Some(b'[') => {
                let end = paired_end(text, index, b'[', b']')?;
                match ascii_at(text, end) {
                    Some(b'(') => paired_end(text, end, b'(', b')')?,
                    Some(b'[') => paired_end(text, end, b'[', b']')?,
                    _ => end,
                }
            }
            Some(b'*' | b'_' | b'`' | b'~') => delimited_end(text, index, start, classify)?,
            Some(b'&') => entity_end(text, index).unwrap_or(index + 1),
            _ => index + 1,
        };
    }
    None
}

fn ascii_at(text: &[u16], index: usize) -> Option<u8> {
    u8::try_from(*text.get(index)?).ok()
}

fn is_space(unit: u16) -> bool {
    // ECMAScript whitespace plus line terminators (not Rust's White_Space).
    matches!(unit, 0x0009..=0x000d | 0x0020 | 0x00a0 | 0x1680 | 0x2000..=0x200a
        | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff)
}

fn after_space(text: &[u16], mut index: usize) -> usize {
    while text.get(index).is_some_and(|&unit| is_space(unit)) {
        index += 1;
    }
    index
}

fn after_horizontal_space(text: &[u16], mut index: usize) -> usize {
    while matches!(ascii_at(text, index), Some(b' ' | b'\t')) {
        index += 1;
    }
    index
}

fn is_block_start(text: &[u16], start: usize) -> bool {
    // The original check examines only four preceding code units.
    let preceding = &text[start.saturating_sub(4)..start];
    let indent = preceding
        .rsplit(|&unit| unit == u16::from(b'\n'))
        .next()
        .unwrap_or_default();
    indent.len() <= 3 && indent.iter().all(|&unit| unit == u16::from(b' '))
}

fn block_prefix_end(text: &[u16], start: usize) -> Option<usize> {
    let marker_end = match ascii_at(text, start)? {
        b'#' => run_end(text, start).min(start + 6),
        b'>' | b'-' | b'+' | b'*' => start + 1,
        b'0'..=b'9' => {
            let mut end = start + 1;
            while end < start + 9 && ascii_at(text, end).is_some_and(|unit| unit.is_ascii_digit()) {
                end += 1;
            }
            if !matches!(ascii_at(text, end), Some(b'.' | b')')) {
                return None;
            }
            end + 1
        }
        _ => return None,
    };
    let end = after_horizontal_space(text, marker_end);
    if end == marker_end {
        return None;
    }
    if ascii_at(text, end) == Some(b'[')
        && matches!(ascii_at(text, end + 1), Some(b' ' | b'x' | b'X'))
        && ascii_at(text, end + 2) == Some(b']')
    {
        let task_end = after_horizontal_space(text, end + 3);
        if task_end > end + 3 {
            return Some(task_end);
        }
    }
    Some(end)
}

fn run_end(text: &[u16], start: usize) -> usize {
    let mut index = start + 1;
    while text.get(index) == Some(&text[start]) {
        index += 1;
    }
    index
}

fn paired_end(text: &[u16], start: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 1;
    let mut index = start + 1;
    while index < text.len() {
        match ascii_at(text, index) {
            Some(b'\\') => index += 1,
            Some(unit) if unit == open => depth += 1,
            Some(unit) if unit == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn delimited_end(
    text: &[u16],
    offset: usize,
    start: usize,
    classify: LetterOrNumber,
) -> Option<usize> {
    let marker = text[offset];
    let opening_end = run_end(text, offset);
    let opening_len = opening_end - offset;
    let is_code = marker == u16::from(b'`');
    if (marker == u16::from(b'~') && opening_len != 2)
        || (marker == u16::from(b'_') && offset > start && classify(text[offset - 1]))
        || (!is_code && text.get(opening_end).is_some_and(|&unit| is_space(unit)))
    {
        return Some(opening_end);
    }
    let mut index = opening_end;
    while let Some(&unit) = text.get(index) {
        if !is_code && unit == u16::from(b'\\') {
            index += 2;
        } else if unit == marker {
            let end = run_end(text, index);
            if end - index == opening_len && (is_code || !is_space(text[index - 1])) {
                return Some(end);
            }
            index = end;
        } else {
            index += 1;
        }
    }
    None
}

fn fence_end(text: &[u16], offset: usize) -> Option<usize> {
    let opening_end = run_end(text, offset);
    let marker_count = opening_end - offset;
    let line_end = opening_end
        + text[opening_end..]
            .iter()
            .position(|&unit| matches!(unit, 10 | 13))?;
    let first_line = after_newline(text, line_end)?;
    for line in first_line..text.len() {
        // The multiline closing expression also recognizes bare CR and
        // Unicode line/paragraph separators before the closing fence.
        if !matches!(text[line - 1], 10 | 13 | 0x2028 | 0x2029) {
            continue;
        }
        let mut start = line;
        while start < line + 3 && ascii_at(text, start) == Some(b' ') {
            start += 1;
        }
        if text.get(start) == Some(&text[offset]) {
            let end = run_end(text, start);
            if end - start >= marker_count
                && let Some(end) = after_newline(text, after_horizontal_space(text, end))
            {
                return Some(end);
            }
        }
    }
    None
}

fn after_newline(text: &[u16], offset: usize) -> Option<usize> {
    let index = offset + usize::from(ascii_at(text, offset) == Some(b'\r'));
    (ascii_at(text, index) == Some(b'\n')).then_some(index + 1)
}

fn entity_end(text: &[u16], offset: usize) -> Option<usize> {
    let mut index = offset + 1;
    if ascii_at(text, index) == Some(b'#') {
        index += 1;
        let is_hex = matches!(ascii_at(text, index), Some(b'x' | b'X'));
        index += usize::from(is_hex);
        let begin = index;
        while ascii_at(text, index).is_some_and(|unit| {
            if is_hex {
                unit.is_ascii_hexdigit()
            } else {
                unit.is_ascii_digit()
            }
        }) {
            index += 1;
        }
        if index == begin {
            return None;
        }
    } else {
        if !ascii_at(text, index).is_some_and(|unit| unit.is_ascii_alphabetic()) {
            return None;
        }
        while ascii_at(text, index).is_some_and(|unit| unit.is_ascii_alphanumeric()) {
            index += 1;
        }
    }
    (ascii_at(text, index) == Some(b';')).then_some(index + 1)
}

#[cfg(test)]
mod tests {
    use super::next_boundary;

    fn front(text: &str) -> Option<String> {
        let text: Vec<_> = text.encode_utf16().collect();
        // Supply category results for the BMP letters/numbers in these fixtures.
        next_boundary(&text, 0, |unit| matches!(unit, 0x00e9 | 0x2163))
            .map(|end| String::from_utf16_lossy(&text[..end]))
    }

    #[test]
    fn syntax_and_unicode_are_only_revealed_at_confirmed_boundaries() {
        for held in [
            "trailing",
            "**two words",
            "`with spaces",
            "~~two words",
            "[nested [label]",
            "[nested [label]](a(b)",
            "[label][nested [ref]",
            "[label](destination)",
            "word\\ next",
            "# ",
            "> - [x] ",
            "123456789. ",
            "&amp;",
            "👩‍💻",
            "cafe\u{301}",
            "𐐀_unclosed rest",
            "a\u{85}b",
            "a\u{200b}b",
        ] {
            assert_eq!(front(held), None, "{held:?}");
        }
        for unit in [
            "# Heading ",
            "> - [x] 👩‍💻 ",
            "123456789) Name ",
            "**two words** ",
            "~~two words~~ ",
            "`with spaces` ",
            "``with ` spaces`` ",
            "**escaped \\* stars** ",
            "[nested [label]](a(b)\\)c) ",
            "[label][nested [ref]] ",
            "[es\\]caped] ",
            "word\\ next ",
            "&#x1F469;&amp;&#123; ",
            "cafe\u{301}\u{feff}",
            "é_tail\u{a0}",
            "Ⅳ_id ",
        ] {
            assert_eq!(
                front(&format!("{unit}trailing")).as_deref(),
                Some(unit),
                "{unit:?}"
            );
        }
    }

    #[test]
    fn fences_require_a_confirmed_closing_line_with_the_right_marker_and_length() {
        for held in [
            "```js",
            "```js\ncode\n```",
            "````lang\r\ncode\r\n```\r\n",
            "~~~\ncode\n    ~~~\n",
        ] {
            assert_eq!(front(held), None, "{held:?}");
        }
        for unit in [
            "  ```js\ncode\n   ```` \n",
            "~~~lang\r\ncode\u{2028}~~~\t\r\n",
        ] {
            assert_eq!(front(&format!("{unit}next")).as_deref(), Some(unit));
        }
    }
}
