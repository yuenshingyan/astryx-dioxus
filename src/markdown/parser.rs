// Adapted from Astryx Markdown/parser.ts. See THIRD_PARTY_NOTICES.md.

use std::collections::HashMap;

use super::character_references::{decode_literal, reference};
use super::url::markdown_url;

const MAX_DEPTH: usize = 100;

pub(super) enum Block {
    Heading(u8, Vec<Inline>),
    Paragraph(Vec<Inline>),
    Table(Table),
    Quote(Vec<Block>),
    List {
        start: Option<i32>,
        items: Vec<Item>,
    },
    Fence {
        code: String,
        language: String,
        is_diff: bool,
    },
    Rule,
}

pub(super) struct Table {
    pub(super) header: Vec<Vec<Inline>>,
    pub(super) alignments: Vec<CellAlignment>,
    pub(super) rows: Vec<Vec<Vec<Inline>>>,
}

#[derive(Clone, Copy)]
pub(super) enum CellAlignment {
    Default,
    Start,
    Center,
    End,
}

pub(super) struct Item {
    pub(super) checked: Option<bool>,
    pub(super) blocks: Vec<Block>,
}

pub(super) enum Inline {
    Text(String),
    Delimiter(String),
    Code(String),
    Emphasis(Vec<Self>),
    Strong(Vec<Self>),
    Delete(Vec<Self>),
    Link(String, Vec<Self>),
    Image { src: String, alt: String },
    Break,
}

pub(super) fn parse_blocks(source: &str) -> Vec<Block> {
    let lines: Vec<_> = source.split('\n').collect();
    blocks(&lines, 0)
}

fn blocks(mut lines: &[&str], depth: usize) -> Vec<Block> {
    let mut output = Vec::new();
    while let Some((&line, rest)) = lines.split_first() {
        if line.trim().is_empty() {
            lines = rest;
        } else if depth == MAX_DEPTH {
            output.push(Block::Paragraph(vec![Inline::Text(lines.join("\n"))]));
            break;
        } else if let Some((marker, count, info)) = fence(line) {
            let close = rest.iter().position(|line| {
                fence(line).is_some_and(|(end, length, tail)| {
                    end == marker && length >= count && tail.trim().is_empty()
                })
            });
            let content = &rest[..close.unwrap_or(rest.len())];
            let indent = indentation(line);
            let code = content
                .iter()
                .map(|line| &line[indentation(line).min(indent)..])
                .collect::<Vec<_>>()
                .join("\n");
            let language = info.split_whitespace().next().unwrap_or_default();
            let is_diff = language == "diff" || language.starts_with("diff-");
            let language = if language == "diff" {
                "plaintext"
            } else {
                language.strip_prefix("diff-").unwrap_or(language)
            };
            output.push(Block::Fence {
                code,
                language: language.to_owned(),
                is_diff,
            });
            lines = close.map_or(&[], |index| &rest[index + 1..]);
        } else if let Some((level, text)) = heading(line) {
            output.push(Block::Heading(level, parse_inline(text)));
            lines = rest;
        } else if is_rule(line) {
            output.push(Block::Rule);
            lines = rest;
        } else if quoted(line).is_some() {
            let content: Vec<_> = lines.iter().map_while(|line| quoted(line)).collect();
            lines = &lines[content.len()..];
            output.push(Block::Quote(blocks(&content, depth + 1)));
        } else if let Some(first) = list_marker(line) {
            let (items, remaining) = list_items(lines, first, depth);
            output.push(Block::List {
                start: first.start,
                items,
            });
            lines = remaining;
        } else if let Some((header, alignments)) = table_start(lines) {
            let (table, remaining) = table_body(&lines[2..], header, alignments);
            output.push(Block::Table(table));
            lines = remaining;
        } else {
            let length = (1..lines.len())
                .find(|&i| {
                    lines[i].trim().is_empty()
                        || starts_block(lines[i])
                        || table_start(&lines[i..]).is_some()
                })
                .unwrap_or(lines.len());
            output.push(Block::Paragraph(parse_inline(&lines[..length].join("\n"))));
            lines = &lines[length..];
        }
    }
    output
}

fn indentation(line: &str) -> usize {
    line.bytes().take_while(|&byte| byte == b' ').count()
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let indent = indentation(line);
    let trimmed = &line[indent..];
    let count = trimmed.bytes().take_while(|&byte| byte == b'#').count();
    (indent <= 3 && (1..=6).contains(&count)).then_some(())?;
    Some((
        count as u8,
        trimmed[count..].strip_prefix(' ')?.trim_start_matches(' '),
    ))
}

fn fence(line: &str) -> Option<(u8, usize, &str)> {
    let indent = indentation(line);
    let trimmed = &line[indent..];
    let marker = *trimmed.as_bytes().first()?;
    if indent > 3 || !matches!(marker, b'`' | b'~') {
        return None;
    }
    let length = trimmed.bytes().take_while(|&byte| byte == marker).count();
    (length >= 3).then(|| (marker, length, &trimmed[length..]))
}

fn is_rule(line: &str) -> bool {
    let mut chars = line.bytes().filter(|&byte| byte != b' ');
    let Some(marker @ (b'*' | b'-' | b'_')) = chars.next() else {
        return false;
    };
    chars.next() == Some(marker) && chars.next() == Some(marker) && chars.all(|byte| byte == marker)
}

fn quoted(line: &str) -> Option<&str> {
    let indent = indentation(line);
    (indent <= 3).then_some(())?;
    let content = line[indent..].strip_prefix('>')?;
    Some(content.strip_prefix([' ', '\t']).unwrap_or(content))
}

#[derive(Clone, Copy)]
struct ListMarker<'a> {
    indent: usize,
    marker: u8,
    width: usize,
    start: Option<i32>,
    text: &'a str,
}

fn list_marker(line: &str) -> Option<ListMarker<'_>> {
    let indent = indentation(line);
    if indent > 9 {
        return None;
    }
    let trimmed = &line[indent..];
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    let marker = *trimmed.as_bytes().get(digits)?;
    let start = match (digits, marker) {
        (0, b'-' | b'+' | b'*') => None,
        (1..=9, b'.' | b')') => Some(trimmed[..digits].parse().ok()?),
        _ => return None,
    };
    let text = trimmed[digits + 1..].strip_prefix(' ')?;
    let padding = indentation(text).min(3);
    Some(ListMarker {
        indent,
        start,
        marker,
        width: indent + digits + 2 + padding,
        text: &text[padding..],
    })
}

fn starts_block(line: &str) -> bool {
    heading(line).is_some()
        || fence(line).is_some()
        || quoted(line).is_some()
        || is_rule(line)
        || list_marker(line).is_some()
}

fn split_table_row(line: &str) -> (Vec<&str>, bool) {
    let line = line.trim();
    let (content, mut has_pipe) = line
        .strip_prefix('|')
        .map_or((line, false), |content| (content, true));
    let mut cells = Vec::new();
    let mut start = 0;
    let mut is_escaped = false;
    for (index, byte) in content.bytes().enumerate() {
        if byte == b'|' && !is_escaped {
            cells.push(content[start..index].trim());
            start = index + 1;
            has_pipe = true;
        }
        is_escaped = byte == b'\\' && !is_escaped;
    }
    // A closing pipe marks the end of the row, not an extra empty cell.
    if start < content.len() || cells.is_empty() {
        cells.push(content[start..].trim());
    }
    (cells, has_pipe)
}

fn table_start<'a>(lines: &[&'a str]) -> Option<(Vec<&'a str>, Vec<CellAlignment>)> {
    let [header, separator, ..] = lines else {
        return None;
    };
    if !header.contains('|') {
        return None;
    }
    let (header, has_header_pipe) = split_table_row(header);
    let (separator, _) = split_table_row(separator);
    if !has_header_pipe || header.len() != separator.len() {
        return None;
    }
    let alignments = separator
        .into_iter()
        .map(|cell| {
            let start = cell.starts_with(':');
            let end = cell.ends_with(':');
            let dashes = cell.strip_prefix(':').unwrap_or(cell);
            let dashes = dashes.strip_suffix(':').unwrap_or(dashes);
            if dashes.is_empty() || !dashes.bytes().all(|b| b == b'-') {
                return None;
            }
            Some(match (start, end) {
                (true, true) => CellAlignment::Center,
                (true, false) => CellAlignment::Start,
                (false, true) => CellAlignment::End,
                (false, false) => CellAlignment::Default,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((header, alignments))
}

fn table_body<'a, 'b>(
    mut lines: &'a [&'b str],
    header: Vec<&str>,
    alignments: Vec<CellAlignment>,
) -> (Table, &'a [&'b str]) {
    let parse_cell = |cell| inline(cell, 0, true, InlineContext::TableCell);
    let header: Vec<_> = header.into_iter().map(parse_cell).collect();
    let mut rows = Vec::new();
    while let Some((&line, rest)) = lines.split_first() {
        if line.trim().is_empty() || starts_block(line) {
            break;
        }
        let (cells, _) = split_table_row(line);
        rows.push(
            cells
                .into_iter()
                .take(header.len())
                .map(parse_cell)
                .collect(),
        );
        lines = rest;
    }
    (
        Table {
            header,
            alignments,
            rows,
        },
        lines,
    )
}

fn list_items<'a, 'b>(
    mut lines: &'a [&'b str],
    first: ListMarker<'b>,
    depth: usize,
) -> (Vec<Item>, &'a [&'b str]) {
    let mut items = Vec::new();
    while let Some(marker) = lines.first().and_then(|line| list_marker(line)) {
        if marker.indent != first.indent || marker.marker != first.marker || is_rule(lines[0]) {
            break;
        }
        let (checked, text) = match marker.text.as_bytes() {
            [b'[', state @ (b' ' | b'x' | b'X'), b']', b' ', ..] => {
                (Some(*state != b' '), &marker.text[4..])
            }
            _ => (None, marker.text),
        };
        let mut content = vec![text];
        lines = &lines[1..];
        while let Some((&line, rest)) = lines.split_first() {
            if line.trim().is_empty() {
                let next = rest.iter().position(|line| !line.trim().is_empty());
                let Some(next) = next else { break };
                if indentation(rest[next]) < marker.width {
                    lines = &rest[next..];
                    break;
                }
                content.extend(std::iter::repeat_n("", next + 1));
                lines = &rest[next..];
            } else if indentation(line) >= marker.width {
                content.push(&line[marker.width..]);
                lines = rest;
            } else {
                break;
            }
        }
        items.push(Item {
            checked,
            blocks: blocks(&content, depth + 1),
        });
    }
    (items, lines)
}

#[derive(Clone, Copy)]
enum InlineContext {
    Prose,
    TableCell,
}

pub(super) fn parse_inline(source: &str) -> Vec<Inline> {
    inline(source, 0, true, InlineContext::Prose)
}

#[derive(Default)]
struct Index {
    ticks: HashMap<usize, usize>,
    brackets: HashMap<usize, usize>,
    parens: HashMap<usize, usize>,
}

impl Index {
    fn new(source: &str) -> Self {
        let bytes = source.as_bytes();
        let mut result = Self::default();
        let mut last_ticks = HashMap::new();
        let mut offset = bytes.len();
        while offset > 0 {
            offset -= 1;
            if bytes[offset] == b'`' {
                let end = offset + 1;
                while offset > 0 && bytes[offset - 1] == b'`' {
                    offset -= 1;
                }
                if let Some(next) = last_ticks.insert(end - offset, offset) {
                    result.ticks.insert(offset, next);
                }
                // A backslash may have escaped the first tick of this run.
                if offset > 0 && bytes[offset - 1] == b'\\' && end - offset > 1 {
                    if let Some(&next) = last_ticks.get(&(end - offset - 1)) {
                        result.ticks.insert(offset + 1, next);
                    }
                }
            }
        }
        let mut brackets = Vec::new();
        let mut parens = Vec::new();
        let mut code_end = 0;
        let mut offset = 0;
        while offset < bytes.len() {
            match bytes[offset] {
                b'\\' if bytes.get(offset + 1).is_some_and(u8::is_ascii_punctuation) => {
                    offset += 2;
                    continue;
                }
                b'`' if offset >= code_end => {
                    if let Some(&close) = result.ticks.get(&offset) {
                        code_end =
                            close + bytes[offset..].iter().take_while(|&&b| b == b'`').count();
                    } else {
                        while bytes.get(offset + 1) == Some(&b'`') {
                            offset += 1;
                        }
                    }
                }
                b'[' if offset >= code_end => brackets.push(offset),
                b']' if offset >= code_end => {
                    if let Some(open) = brackets.pop() {
                        result.brackets.insert(open, offset);
                    }
                }
                b'(' => parens.push(offset),
                b')' => {
                    if let Some(open) = parens.pop() {
                        result.parens.insert(open, offset);
                    }
                }
                _ => {}
            }
            offset += 1;
        }
        result
    }

    fn destination<'a>(
        &self,
        source: &'a str,
        bracket: usize,
    ) -> Option<(&'a str, &'a str, usize)> {
        let &close = self.brackets.get(&bracket)?;
        let &end = self.parens.get(&(close + 1))?;
        let raw = source[close + 2..end].trim();
        let url = if let Some(angle) = raw.strip_prefix('<') {
            let (url, tail) = angle.split_once('>')?;
            if !tail.is_empty() && !tail.starts_with(char::is_whitespace) {
                return None;
            }
            url
        } else {
            raw.split_whitespace().next().unwrap_or_default()
        };
        Some((&source[bracket + 1..close], url, end + 1))
    }
}

struct Delimiter {
    index: usize,
    marker: u8,
    count: usize,
    can_close: bool,
}

fn push_text(nodes: &mut Vec<Inline>, text: &str) {
    if !text.is_empty() {
        if let Some(Inline::Text(previous)) = nodes.last_mut() {
            previous.push_str(text);
        } else {
            nodes.push(Inline::Text(text.to_owned()));
        }
    }
}

fn inline(source: &str, depth: usize, can_link: bool, context: InlineContext) -> Vec<Inline> {
    if depth >= MAX_DEPTH {
        return vec![Inline::Text(source.to_owned())];
    }
    let index = Index::new(source);
    let bytes = source.as_bytes();
    let mut nodes = Vec::new();
    let mut openers = Vec::<Delimiter>::new();
    let mut offset = 0;
    while let Some(&byte) = bytes.get(offset) {
        let tail = &source[offset..];
        let mut length = 1;
        match byte {
            b'\\' if bytes.get(offset + 1) == Some(&b'\n') => {
                nodes.push(Inline::Break);
                length = 2;
            }
            b'\\' if bytes.get(offset + 1).is_some_and(u8::is_ascii_punctuation) => {
                push_text(&mut nodes, &tail[1..2]);
                length = 2;
            }
            b'`' => {
                let count = tail.bytes().take_while(|&b| b == byte).count();
                if let Some(&close) = index.ticks.get(&offset) {
                    let code = &source[offset + count..close];
                    nodes.push(Inline::Code(match context {
                        InlineContext::Prose => code.to_owned(),
                        InlineContext::TableCell => code.replace("\\|", "|"),
                    }));
                    length = close + count - offset;
                } else {
                    push_text(&mut nodes, &tail[..count]);
                    length = count;
                }
            }
            b'[' | b'!' if byte == b'[' || tail.starts_with("![") => {
                let is_image = byte == b'!';
                if (is_image || can_link)
                    && let Some((label, raw, end)) =
                        index.destination(source, offset + usize::from(is_image))
                {
                    let url = markdown_url(&decode_literal(raw));
                    match url {
                        Some(src) if is_image => {
                            let alt = plain_text(&inline(label, depth + 1, false, context));
                            nodes.push(Inline::Image { src, alt });
                        }
                        Some(url) => {
                            nodes.push(Inline::Link(url, inline(label, depth + 1, false, context)))
                        }
                        None => push_text(&mut nodes, &source[offset..end]),
                    }
                    length = end - offset;
                } else {
                    push_text(&mut nodes, &tail[..1]);
                }
            }
            b'*' | b'_' => {
                length = tail.bytes().take_while(|&b| b == byte).count();
                let left = source[..offset].chars().next_back();
                let right = tail[length..].chars().next();
                let (can_open, can_close) = flanking(byte, left, right);
                let mut remaining = length;
                while can_close && remaining > 0 && length <= 3 {
                    let Some(at) = openers.iter().rposition(|opener| {
                        opener.marker == byte
                            && (!(can_open || opener.can_close)
                                || !(opener.count + remaining).is_multiple_of(3)
                                || (opener.count.is_multiple_of(3) && remaining.is_multiple_of(3)))
                    }) else {
                        break;
                    };
                    openers.truncate(at + 1);
                    let Some(opener) = openers.last_mut() else {
                        break;
                    };
                    let used = opener.count.min(remaining).min(2);
                    let children = nodes.split_off(opener.index + 1);
                    opener.count -= used;
                    remaining -= used;
                    if opener.count == 0 {
                        nodes.pop();
                        openers.pop();
                    } else {
                        nodes[opener.index] =
                            Inline::Delimiter(char::from(byte).to_string().repeat(opener.count));
                    }
                    nodes.push(if used == 2 {
                        Inline::Strong(children)
                    } else {
                        Inline::Emphasis(children)
                    });
                }
                if remaining > 0 {
                    if can_open && length <= 3 && depth + openers.len() < MAX_DEPTH {
                        openers.push(Delimiter {
                            index: nodes.len(),
                            marker: byte,
                            count: remaining,
                            can_close,
                        });
                        nodes.push(Inline::Delimiter(tail[..remaining].to_owned()));
                    } else {
                        push_text(&mut nodes, &tail[..remaining]);
                    }
                }
            }
            b'~' if tail.starts_with("~~") => {
                if let Some(end) = tail[2..].find("~~") {
                    nodes.push(Inline::Delete(inline(
                        &tail[2..2 + end],
                        depth + 1,
                        can_link,
                        context,
                    )));
                    length = end + 4;
                } else {
                    push_text(&mut nodes, "~~");
                    length = 2;
                }
            }
            b'&' => {
                if let Some((value, consumed)) = reference(tail) {
                    push_text(&mut nodes, &value);
                    length = consumed;
                } else {
                    push_text(&mut nodes, "&");
                }
            }
            b' ' => {
                length = tail.bytes().take_while(|&b| b == b' ').count();
                if length >= 2 && tail.as_bytes().get(length) == Some(&b'\n') {
                    nodes.push(Inline::Break);
                    length += 1;
                } else {
                    push_text(&mut nodes, &tail[..length]);
                }
            }
            _ => {
                length = tail.chars().next().map_or(1, char::len_utf8);
                push_text(&mut nodes, &tail[..length]);
            }
        }
        offset += length;
    }
    nodes
}

fn flanking(marker: u8, left: Option<char>, right: Option<char>) -> (bool, bool) {
    let whitespace = |c: Option<char>| c.is_none_or(char::is_whitespace);
    let punct = |c: Option<char>| {
        c.is_some_and(|c| {
            c.is_ascii_punctuation()
                || (!c.is_ascii() && !c.is_alphanumeric() && !c.is_whitespace())
        })
    };
    let opens = !whitespace(right) && (!punct(right) || whitespace(left) || punct(left));
    let closes = !whitespace(left) && (!punct(left) || whitespace(right) || punct(right));
    if marker == b'_' {
        (
            opens && (!closes || punct(left)),
            closes && (!opens || punct(right)),
        )
    } else {
        (opens, closes)
    }
}

pub(super) fn plain_text(nodes: &[Inline]) -> String {
    let mut text = String::new();
    for node in nodes {
        match node {
            Inline::Text(value)
            | Inline::Delimiter(value)
            | Inline::Code(value)
            | Inline::Image { alt: value, .. } => text.push_str(value),
            Inline::Emphasis(children)
            | Inline::Strong(children)
            | Inline::Delete(children)
            | Inline::Link(_, children) => text.push_str(&plain_text(children)),
            Inline::Break => text.push('\n'),
        }
    }
    text
}
