// Adapted from Astryx Markdown/parser.ts. See THIRD_PARTY_NOTICES.md.

use super::character_references::decode_literal;
use super::parser::Inline;
use super::url::markdown_url;

/// Literal autolink grammar used in Markdown prose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkdownAutolink {
    /// GitHub-Flavored Markdown URLs and emails, including angle autolinks.
    Gfm,
}

pub(super) fn angle(source: &str) -> Option<(Inline, usize)> {
    let end = source[1..].find(|ch: char| ch.is_whitespace() || matches!(ch, '<' | '>'))? + 1;
    if source.as_bytes()[end] != b'>' {
        return None;
    }
    let raw = &source[1..end];
    let value = decode_literal(raw);
    let href = if raw.split_once(':').is_some_and(|(scheme, _)| {
        let mut bytes = scheme.bytes();
        bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
            && bytes.all(|byte| byte.is_ascii_alphanumeric() || b"+.-".contains(&byte))
    }) {
        markdown_url(&value)
    } else if let Some((local, domain)) = raw.split_once('@')
        && !local.is_empty()
        && local.bytes().all(is_local)
        && email_domain_len(domain) == Some(domain.len())
    {
        markdown_url(&format!("mailto:{value}"))
    } else {
        return None;
    };
    let node = href.map_or_else(
        || Inline::Literal(source[..=end].to_owned()),
        |url| link(url, &value),
    );
    Some((node, end + 1))
}

pub(super) fn transform(nodes: Vec<Inline>) -> Vec<Inline> {
    let mut result = Vec::with_capacity(nodes.len());
    for node in nodes {
        match node {
            Inline::Text(text) => split_text(&text, &mut result),
            Inline::Strong(children) => result.push(Inline::Strong(transform(children))),
            Inline::Emphasis(children) => result.push(Inline::Emphasis(transform(children))),
            Inline::Delete(children) => result.push(Inline::Delete(transform(children))),
            _ => result.push(node),
        }
    }
    result
}

fn split_text(text: &str, output: &mut Vec<Inline>) {
    let mut cursor = 0;
    let mut candidates = text.char_indices().peekable();
    while let Some((start, ch)) = candidates.next() {
        let tail = &text[start..];
        let previous = start.checked_sub(1).map(|index| text.as_bytes()[index]);
        let hit = if matches!(ch, 'h' | 'w')
            && !previous.is_some_and(|byte| byte.is_ascii_alphanumeric() || b"/=".contains(&byte))
        {
            let prefix = ["https://", "http://", "www."]
                .into_iter()
                .find(|prefix| tail.starts_with(prefix));
            prefix.and_then(|prefix| {
                let end = tail
                    .find(|ch: char| ch.is_whitespace() || matches!(ch, '<' | '>'))
                    .unwrap_or(tail.len());
                let display = peel(&tail[..end]);
                if display.len() <= prefix.len() {
                    return None;
                }
                let href = if prefix == "www." {
                    format!("http://{display}")
                } else {
                    display.to_owned()
                };
                Some((start, start + display.len(), href))
            })
        } else if ch == '@' {
            let local_start = text.as_bytes()[cursor..start]
                .iter()
                .rposition(|&byte| !is_local(byte))
                .map_or(cursor, |index| cursor + index + 1);
            let before = &text.as_bytes()[..local_start];
            if local_start == start
                || before
                    .last()
                    .is_some_and(|&byte| byte == b'@' || is_local(byte))
                || before.ends_with(b"mailto:")
            {
                None
            } else {
                email_domain_len(&tail[1..]).map(|len| {
                    let end = start + 1 + len;
                    (
                        local_start,
                        end,
                        format!("mailto:{}", &text[local_start..end]),
                    )
                })
            }
        } else {
            None
        };
        let Some((start, end, url)) = hit else {
            continue;
        };
        let Some(url) = markdown_url(&url) else {
            continue;
        };
        if start > cursor {
            output.push(Inline::Text(text[cursor..start].to_owned()));
        }
        output.push(link(url, &text[start..end]));
        cursor = end;
        while candidates.next_if(|&(index, _)| index < end).is_some() {}
    }
    if cursor < text.len() {
        output.push(Inline::Text(text[cursor..].to_owned()));
    }
}

fn link(url: String, display: &str) -> Inline {
    Inline::Link(url, vec![Inline::Text(display.to_owned())])
}

fn is_local(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"._%+-".contains(&byte)
}

fn email_domain_len(domain: &str) -> Option<usize> {
    let label = |byte: &u8| byte.is_ascii_alphanumeric() || *byte == b'-';
    let mut end = domain.bytes().take_while(label).count();
    if end == 0 {
        return None;
    }
    let mut has_dot = false;
    while domain.as_bytes().get(end) == Some(&b'.') {
        let size = domain[end + 1..].bytes().take_while(label).count();
        if size == 0 {
            break;
        }
        has_dot = true;
        end += 1 + size;
    }
    has_dot.then_some(end)
}

fn peel(mut url: &str) -> &str {
    let mut parens = url.bytes().fold(0isize, |balance, byte| match byte {
        b'(' => balance + 1,
        b')' => balance - 1,
        _ => balance,
    });
    while let Some(&last) = url.as_bytes().last() {
        if last == b')' && parens < 0 {
            parens += 1;
        } else if !b"?!.,:*_~".contains(&last) {
            break;
        }
        url = &url[..url.len() - 1];
    }
    url
}
