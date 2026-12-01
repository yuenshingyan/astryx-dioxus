use std::borrow::Cow;
use std::collections::VecDeque;
use std::ops::Range;

use self::CodeTokenKind as TokenKind;
use super::grammar::ImportedSyntax::{
    Dockerfile, Graphql, Java, Lua, ObjectiveC, Powershell, Ruby, Thrift, Toml,
};
use super::grammar::{Grammar, ImportedSyntax};

#[derive(Clone, Copy)]
pub(super) enum DiffLineKind {
    Context,
    Added,
    Removed,
    Header,
}

impl DiffLineKind {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Context => "context",
            Self::Added => "added",
            Self::Removed => "removed",
            Self::Header => "header",
        }
    }
}

pub(super) fn classify_diff_line(lines: &[&str], index: usize) -> DiffLineKind {
    let line = lines[index];
    let is_file_header = |i| {
        matches!(lines.get(i..i + 3), Some([old, new, hunk])
            if old.starts_with("--- ") && new.starts_with("+++ ") && hunk.starts_with("@@"))
    };
    if line.starts_with("@@") || is_file_header(index) || (index > 0 && is_file_header(index - 1)) {
        DiffLineKind::Header
    } else if line.starts_with('+') {
        DiffLineKind::Added
    } else if line.starts_with('-') {
        DiffLineKind::Removed
    } else {
        DiffLineKind::Context
    }
}

/// The syntax palette slot to apply to a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeTokenKind {
    Keyword,
    String,
    Comment,
    Number,
    Function,
    Type,
    Variable,
    Operator,
    Constant,
    Tag,
    Attribute,
    Property,
    Punctuation,
}

impl CodeTokenKind {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Keyword => "keyword",
            Self::String => "string",
            Self::Comment => "comment",
            Self::Number => "number",
            Self::Function => "function",
            Self::Type => "type",
            Self::Variable => "variable",
            Self::Operator => "operator",
            Self::Constant => "constant",
            Self::Tag => "tag",
            Self::Attribute => "attribute",
            Self::Property => "property",
            Self::Punctuation => "punctuation",
        }
    }
}

/// A syntax token positioned on UTF-8 byte boundaries in the tokenizer input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeToken {
    /// Palette slot for this range.
    pub kind: CodeTokenKind,
    /// Half-open byte range. Invalid ranges are ignored.
    pub range: Range<usize>,
}

pub(super) struct CustomTokens {
    tokens: VecDeque<CodeToken>,
    offset: usize,
}

impl CustomTokens {
    pub(super) fn new(source: &str, mut tokens: Vec<CodeToken>) -> Self {
        tokens.retain(|token| !token.range.is_empty() && source.get(token.range.clone()).is_some());
        tokens.sort_by_key(|token| token.range.start);
        Self {
            tokens: tokens.into(),
            offset: 0,
        }
    }

    pub(super) fn line<'a>(&mut self, line: &'a str) -> Vec<(Option<CodeTokenKind>, &'a str)> {
        let end = self.offset + line.len();
        let mut cursor = self.offset;
        let mut runs = Vec::new();
        while let Some(token) = self.tokens.front() {
            if token.range.start >= end {
                break;
            }
            let start = token.range.start.max(cursor);
            let stop = token.range.end.min(end);
            if start < stop {
                if cursor < start {
                    runs.push((None, &line[cursor - self.offset..start - self.offset]));
                }
                runs.push((
                    Some(token.kind),
                    &line[start - self.offset..stop - self.offset],
                ));
                cursor = stop;
            }
            if token.range.end > end {
                break;
            }
            self.tokens.pop_front();
        }
        if cursor < end {
            runs.push((None, &line[cursor - self.offset..]));
        }
        self.offset = end + 1;
        runs
    }
}

struct Delimited {
    end: Cow<'static, str>,
    kind: TokenKind,
    has_escapes: bool,
}

pub(super) struct Lexer {
    grammar: Grammar,
    continuation: Option<Delimited>,
}

impl Lexer {
    pub(super) fn new(grammar: Grammar) -> Self {
        Self {
            grammar,
            continuation: None,
        }
    }

    // Keep offsets on UTF-8 boundaries and never include display-only gutter text.
    pub(super) fn line<'a>(&mut self, mut line: &'a str) -> Vec<(Option<TokenKind>, &'a str)> {
        let mut tokens = Vec::new();
        let mut plain_start = line;
        let mut plain_len = 0;
        let mut is_line_start = true;
        let mut previous = "";
        while let Some(first) = line.chars().next() {
            let (len, kind) = self
                .next(line, is_line_start, previous)
                .map_or((first.len_utf8(), None), |(len, kind)| (len, Some(kind)));
            let (text, rest) = line.split_at(len);
            if let Some(kind) = kind.filter(|kind| kind.as_str() != self.grammar.base()) {
                if plain_len != 0 {
                    tokens.push((None, &plain_start[..plain_len]));
                }
                tokens.push((Some(kind), text));
                plain_start = rest;
                plain_len = 0;
            } else {
                plain_len += len;
            }
            if !first.is_whitespace() {
                is_line_start = false;
            }
            previous = text;
            line = rest;
        }
        if plain_len != 0 {
            tokens.push((None, &plain_start[..plain_len]));
        }
        tokens
    }

    fn delimited(&mut self, line: &str, skip: usize, rule: Delimited) -> (usize, TokenKind) {
        let body = &line[skip..];
        let end = if rule.has_escapes {
            quote_end(body, &rule.end)
        } else {
            body.find(rule.end.as_ref())
                .map(|index| index + rule.end.len())
        };
        let kind = rule.kind;
        self.continuation = end.is_none().then_some(rule);
        (end.map_or(line.len(), |end| skip + end), kind)
    }

    fn next(
        &mut self,
        line: &str,
        is_line_start: bool,
        previous: &str,
    ) -> Option<(usize, TokenKind)> {
        let grammar = self.grammar;
        if let Some(rule) = self.continuation.take() {
            return Some(self.delimited(line, 0, rule));
        }
        if let Grammar::Imported(imported) = grammar
            && let Some(token) = self.imported_token(imported.syntax, line, is_line_start)
        {
            return Some(token);
        }
        let comment_end = if grammar == Grammar::Markup && line.starts_with("<!--") {
            Some((4, "-->"))
        } else if (grammar.has_c_comments() || grammar == Grammar::Sql) && line.starts_with("/*") {
            Some((2, "*/"))
        } else {
            None
        };
        if let Some((skip, end)) = comment_end {
            return Some(self.delimited(
                line,
                skip,
                Delimited {
                    end: end.into(),
                    kind: TokenKind::Comment,
                    has_escapes: false,
                },
            ));
        }
        if (grammar.has_c_comments() && line.starts_with("//"))
            || (grammar == Grammar::Sql && line.starts_with("--"))
            || (matches!(
                grammar,
                Grammar::Python | Grammar::Shell | Grammar::Php | Grammar::Yaml
            ) && line.starts_with('#'))
        {
            return Some((line.len(), TokenKind::Comment));
        }
        if grammar == Grammar::Markdown {
            return markdown_token(line, is_line_start);
        }
        if is_line_start
            && matches!(grammar, Grammar::C | Grammar::Cpp)
            && let Some(rest) = line.strip_prefix('#')
        {
            let word = rest.trim_start();
            let len = ascii_prefix(word, is_word_byte);
            if len != 0 {
                return Some((line.len() - word.len() + len, TokenKind::Keyword));
            }
        }
        if let Some(token) = self.string_token(line) {
            return Some(token);
        }
        if let Some(token) = special_token(grammar, line, is_line_start) {
            return Some(token);
        }

        let has_word_boundary = !previous
            .as_bytes()
            .last()
            .is_some_and(|&byte| is_word_byte(byte));
        if grammar != Grammar::Markup && has_word_boundary {
            let len = number_len(grammar, line);
            if len != 0 {
                return Some((len, TokenKind::Number));
            }
        }
        let byte = line.as_bytes()[0];
        if byte.is_ascii_alphabetic()
            || byte == b'_'
            || (grammar == Grammar::JavaScript && byte == b'$')
        {
            let len = ascii_prefix(line, |byte| {
                is_word_byte(byte)
                    || (grammar == Grammar::JavaScript && byte == b'$')
                    || (matches!(grammar, Grammar::Markup | Grammar::Css) && b"-".contains(&byte))
            });
            let word = &line[..len];
            let rest = line[len..].trim_start();
            let kind = if !matches!(grammar, Grammar::Imported(imported) if imported.syntax == Dockerfile)
                && grammar.is_keyword(word)
            {
                TokenKind::Keyword
            } else if (grammar == Grammar::Json && matches!(word, "true" | "false" | "null"))
                || (grammar == Grammar::Yaml
                    && ["true", "false", "yes", "no", "on", "off", "null"]
                        .iter()
                        .any(|value| word.eq_ignore_ascii_case(value)))
            {
                TokenKind::Constant
            } else if grammar == Grammar::Markup && rest.starts_with('=') {
                TokenKind::Attribute
            } else if matches!(grammar, Grammar::Css | Grammar::Yaml) && rest.starts_with(':')
                || grammar == Grammar::Hack && matches!(previous, "->" | "::")
            {
                TokenKind::Property
            } else if grammar == Grammar::Rust
                && line[len..]
                    .strip_prefix('!')
                    .is_some_and(|rest| rest.trim_start().starts_with(['(', '[', '{']))
            {
                return Some((len + 1, TokenKind::Function));
            } else if !matches!(grammar, Grammar::Json | Grammar::Yaml | Grammar::Markup)
                && rest.starts_with('(')
            {
                TokenKind::Function
            } else if (grammar.is_c_like()
                || matches!(
                    grammar,
                    Grammar::JavaScript | Grammar::Python | Grammar::Php | Grammar::Hack
                ))
                && byte.is_ascii_uppercase()
            {
                TokenKind::Type
            } else if grammar == Grammar::Json {
                TokenKind::Punctuation
            } else {
                TokenKind::Variable
            };
            return Some((len, kind));
        }
        let (operators, punctuation): (&[u8], &[u8]) = match grammar {
            Grammar::Markup => (b"=", b""),
            Grammar::Json => (b"", b"{}()[]:,"),
            Grammar::Shell => (b"|&<>;!", b"{}()[]"),
            Grammar::Css => (b"+~>*=|^$", b"{}()[];:,"),
            Grammar::Yaml => (b":|>-?", b"{}()[],"),
            Grammar::Sql => (b"+-*/%=<>!|", b"{}()[];,.@"),
            Grammar::Php | Grammar::Hack => (b"+-*/%=!<>&|^~?:.", b"{}()[];,."),
            _ => (b"+-*/%=!<>&|^~?:", b"{}()[];,.@"),
        };
        let len = ascii_prefix(line, |byte| operators.contains(&byte));
        if len > 0 {
            Some((len, TokenKind::Operator))
        } else {
            punctuation
                .contains(&byte)
                .then_some((1, TokenKind::Punctuation))
        }
    }

    fn imported_token(
        &mut self,
        syntax: ImportedSyntax,
        line: &str,
        is_line_start: bool,
    ) -> Option<(usize, TokenKind)> {
        let start_delimited =
            |lexer: &mut Self, skip, end: Cow<'static, str>, kind, has_escapes| {
                lexer.delimited(
                    line,
                    skip,
                    Delimited {
                        end,
                        kind,
                        has_escapes,
                    },
                )
            };
        let long_lua = |text: &str| {
            let after_bracket = text.strip_prefix('[')?;
            let equals = ascii_prefix(after_bracket, |byte| byte == b'=');
            after_bracket[equals..]
                .starts_with('[')
                .then(|| (equals + 2, format!("]{}]", &after_bracket[..equals])))
        };
        if syntax == Lua {
            if let Some(comment) = line.strip_prefix("--") {
                return Some(if let Some((skip, end)) = long_lua(comment) {
                    start_delimited(self, 2 + skip, end.into(), TokenKind::Comment, false)
                } else {
                    (line.len(), TokenKind::Comment)
                });
            }
            if let Some((skip, end)) = long_lua(line) {
                return Some(start_delimited(
                    self,
                    skip,
                    end.into(),
                    TokenKind::String,
                    false,
                ));
            }
        }
        if syntax == Powershell && line.starts_with("<#") {
            return Some(start_delimited(
                self,
                2,
                "#>".into(),
                TokenKind::Comment,
                false,
            ));
        }
        if matches!(
            syntax,
            Dockerfile | Graphql | Powershell | Ruby | Thrift | Toml
        ) && line.starts_with('#')
        {
            return Some((line.len(), TokenKind::Comment));
        }
        if matches!(syntax, Graphql | Java | Toml) && line.starts_with("\"\"\"") {
            return Some(start_delimited(
                self,
                3,
                "\"\"\"".into(),
                TokenKind::String,
                syntax == Toml,
            ));
        }
        if syntax == Toml && line.starts_with("'''") {
            return Some(start_delimited(
                self,
                3,
                "'''".into(),
                TokenKind::String,
                false,
            ));
        }
        if syntax == Toml && is_line_start {
            if line.starts_with('[')
                && let Some(end) = line.find(']')
            {
                return Some((
                    end + 1 + usize::from(line[end + 1..].starts_with(']')),
                    TokenKind::Tag,
                ));
            }
            let len = ascii_prefix(line, |byte| is_word_byte(byte) || b".-'\"".contains(&byte));
            if len > 0 && line[len..].trim_start().starts_with('=') {
                return Some((len, TokenKind::Property));
            }
        }
        if syntax == ObjectiveC {
            if let Some(body) = line.strip_prefix("@\"") {
                let len = quote_end(body, "\"").map_or(line.len(), |end| end + 2);
                return Some((len, TokenKind::String));
            }
            if is_line_start && let Some(rest) = line.strip_prefix('#') {
                let word = rest.trim_start();
                let len = ascii_prefix(word, is_word_byte);
                if len > 0 {
                    return Some((line.len() - word.len() + len, TokenKind::Keyword));
                }
            }
        }
        if let Grammar::Imported(imported) = self.grammar
            && syntax == Dockerfile
        {
            let len = ascii_prefix(line, is_word_byte);
            let word = &line[..len];
            if word == "AS"
                || is_line_start
                    && imported
                        .keywords
                        .split_ascii_whitespace()
                        .any(|instruction| instruction.eq_ignore_ascii_case(word))
            {
                return Some((len, TokenKind::Keyword));
            }
        }
        if syntax == Powershell {
            let head = ascii_prefix(line, |byte| byte.is_ascii_alphabetic());
            if head > 1
                && line.as_bytes()[0].is_ascii_uppercase()
                && let Some(noun) = line[head..].strip_prefix('-')
                && noun.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
            {
                return Some((
                    head + 1 + ascii_prefix(noun, is_word_byte),
                    TokenKind::Function,
                ));
            }
            if let Some(flag) = line.strip_prefix('-') {
                let len = ascii_prefix(flag, |byte| byte.is_ascii_lowercase());
                if len > 0
                    && !flag
                        .as_bytes()
                        .get(len)
                        .is_some_and(|&byte| is_word_byte(byte))
                {
                    return Some((len + 1, TokenKind::Operator));
                }
            }
        }
        let (prefix, kind) = match (syntax, line.as_bytes()[0]) {
            (Graphql | Ruby | Powershell | Dockerfile, b'$') => ("$", TokenKind::Variable),
            (Ruby, b'@') if line.starts_with("@@") => ("@@", TokenKind::Variable),
            (Ruby, b'@') => ("@", TokenKind::Variable),
            (Ruby, b':') => (":", TokenKind::Constant),
            (Graphql | Java, b'@') => ("@", TokenKind::Constant),
            (ObjectiveC, b'@') => ("@", TokenKind::Keyword),
            _ => return None,
        };
        let body = &line[prefix.len()..];
        let has_braces = syntax == Dockerfile && body.starts_with('{');
        let word = &body[usize::from(has_braces)..];
        let len = ascii_prefix(word, |byte| {
            is_word_byte(byte) || (syntax == Powershell && byte == b':')
        });
        (len > 0).then(|| {
            let end = len + line.len() - word.len();
            (
                end + usize::from(has_braces && line[end..].starts_with('}')),
                kind,
            )
        })
    }

    fn string_token(&mut self, line: &str) -> Option<(usize, TokenKind)> {
        let grammar = self.grammar;
        if let Some((skip, end)) = raw_delimiter(grammar, line) {
            return Some(self.delimited(
                line,
                skip,
                Delimited {
                    end: end.into(),
                    kind: TokenKind::String,
                    has_escapes: false,
                },
            ));
        }
        let multi = match grammar {
            Grammar::Python if line.starts_with("'''") => Some(("'''", true)),
            Grammar::Python | Grammar::Kotlin | Grammar::Swift if line.starts_with("\"\"\"") => {
                Some(("\"\"\"", true))
            }
            Grammar::JavaScript | Grammar::Go if line.starts_with('`') => {
                Some(("`", grammar == Grammar::JavaScript))
            }
            _ => None,
        };
        if let Some((end, has_escapes)) = multi {
            return Some(self.delimited(
                line,
                end.len(),
                Delimited {
                    end: end.into(),
                    kind: TokenKind::String,
                    has_escapes,
                },
            ));
        }
        let prefix = usize::from(
            grammar == Grammar::Python
                && line.starts_with(['f', 'F'])
                && line[1..].starts_with(['\'', '"']),
        );
        let quote = match line.as_bytes()[prefix] {
            b'"' => "\"",
            b'\'' if grammar != Grammar::Json => "'",
            b'`' if grammar == Grammar::Sql => "`",
            _ => return None,
        };
        let body = &line[prefix + 1..];
        // A Rust lifetime isn't a partially typed character literal.
        if grammar == Grammar::Rust
            && quote == "'"
            && body.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '_')
        {
            let len = ascii_prefix(body, is_word_byte);
            if !body[len..].starts_with('\'') {
                return Some((len + 1, TokenKind::Type));
            }
        }
        let end = if grammar == Grammar::Sql && quote == "'" {
            sql_string_end(body)
        } else if grammar == Grammar::Sql || grammar == Grammar::Shell && quote == "'" {
            body.find(quote).map(|end| end + 1)
        } else {
            quote_end(body, quote)
        };
        // For an incomplete quote, consume the remaining line once instead of
        // restarting a potentially long scan at each escaped quote.
        let len = end.map_or(line.len(), |end| end + prefix + 1);
        let kind = if (grammar == Grammar::Json && line[len..].trim_start().starts_with(':'))
            || (grammar == Grammar::Sql && quote != "'")
        {
            TokenKind::Property
        } else {
            TokenKind::String
        };
        Some((len, kind))
    }
}

fn raw_delimiter(grammar: Grammar, line: &str) -> Option<(usize, String)> {
    if grammar == Grammar::Cpp {
        let body = ["R\"", "u8R\"", "uR\"", "UR\"", "LR\""]
            .into_iter()
            .find_map(|prefix| line.strip_prefix(prefix))?;
        let len = body
            .bytes()
            .take(17)
            .take_while(|&byte| byte.is_ascii_graphic() && !b"()\\".contains(&byte))
            .count();
        let delimiter = &body[..len];
        return (len <= 16 && body[len..].starts_with('('))
            .then(|| (line.len() - body.len() + len + 1, format!("){delimiter}\"")));
    }
    let body = match grammar {
        Grammar::Rust => line.strip_prefix("br").or_else(|| line.strip_prefix('r'))?,
        Grammar::Swift if line.starts_with('#') => line,
        _ => return None,
    };
    // Rust caps raw delimiters at 255 hashes. Bound the same scan for Swift
    // so an incomplete run of hashes cannot repeatedly scan the whole suffix.
    let hashes = body
        .bytes()
        .take(256)
        .take_while(|&byte| byte == b'#')
        .count();
    (hashes < 256 && body[hashes..].starts_with('"')).then(|| {
        (
            line.len() - body.len() + hashes + 1,
            format!("\"{}", &body[..hashes]),
        )
    })
}

fn quote_end(body: &str, quote: &str) -> Option<usize> {
    let mut escaped = false;
    for (index, byte) in body.bytes().enumerate() {
        if escaped {
            escaped = false;
        } else if byte == b'\\' {
            escaped = true;
        } else if body.as_bytes()[index..].starts_with(quote.as_bytes()) {
            return Some(index + quote.len());
        }
    }
    None
}

fn sql_string_end(mut body: &str) -> Option<usize> {
    let mut len = 0;
    loop {
        let index = body.find('\'')? + 1;
        len += index;
        let Some(rest) = body[index..].strip_prefix('\'') else {
            return Some(len);
        };
        len += 1;
        body = rest;
    }
}

fn ascii_prefix(text: &str, predicate: impl Fn(u8) -> bool) -> usize {
    text.bytes().take_while(|&byte| predicate(byte)).count()
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn number_len(grammar: Grammar, line: &str) -> usize {
    let signed = usize::from(
        matches!(grammar, Grammar::Json | Grammar::Css | Grammar::Yaml) && line.starts_with('-'),
    );
    let unsigned = &line[signed..];
    if !unsigned.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        return 0;
    }
    if (grammar.is_c_like()
        || matches!(
            grammar,
            Grammar::JavaScript | Grammar::Python | Grammar::Sql | Grammar::Php | Grammar::Hack
        ))
        && let Some(radix) = match unsigned.as_bytes().get(..2) {
            Some(b"0x" | b"0X") => Some(16),
            Some(b"0o" | b"0O") if !matches!(grammar, Grammar::Php | Grammar::Hack) => Some(8),
            Some(b"0b" | b"0B") if !matches!(grammar, Grammar::Php | Grammar::Hack) => Some(2),
            _ => None,
        }
    {
        let digits = ascii_prefix(&unsigned[2..], |byte| {
            byte == b'_' || char::from(byte).is_digit(radix)
        });
        if digits != 0 {
            return number_at_boundary(unsigned, numeric_suffix(grammar, unsigned, 2 + digits));
        }
    }
    let has_underscores = grammar.is_c_like()
        || matches!(
            grammar,
            Grammar::JavaScript | Grammar::Python | Grammar::Sql
        );
    let digits = |text| {
        ascii_prefix(text, |byte| {
            byte.is_ascii_digit() || (has_underscores && byte == b'_')
        })
    };
    let mut len = digits(unsigned);
    if grammar != Grammar::Shell {
        if unsigned[len..].starts_with('.') {
            let fraction = digits(&unsigned[len + 1..]);
            if fraction != 0
                || unsigned
                    .as_bytes()
                    .get(len + 1)
                    .is_some_and(u8::is_ascii_alphabetic)
            {
                len += 1 + fraction;
            }
        }
        if grammar != Grammar::Css && unsigned[len..].starts_with(['e', 'E']) {
            let exponent = &unsigned[len + 1..];
            let sign = usize::from(exponent.starts_with(['+', '-']));
            let exponent_len = ascii_prefix(&exponent[sign..], |byte| byte.is_ascii_digit());
            if exponent_len != 0 {
                len += 1 + sign + exponent_len;
            }
        }
    }
    let len = number_at_boundary(unsigned, numeric_suffix(grammar, unsigned, len));
    if len == 0 { 0 } else { signed + len }
}

fn number_at_boundary(text: &str, len: usize) -> usize {
    if text
        .as_bytes()
        .get(len)
        .is_some_and(|&byte| is_word_byte(byte))
    {
        0
    } else {
        len
    }
}

fn numeric_suffix(grammar: Grammar, text: &str, len: usize) -> usize {
    if grammar.is_c_like() || grammar == Grammar::Sql {
        len + ascii_prefix(&text[len..], |byte| byte.is_ascii_alphabetic())
    } else if grammar == Grammar::Css {
        let unit = ascii_prefix(&text[len..], |byte| byte.is_ascii_alphabetic());
        if matches!(
            &text[len..len + unit],
            "px" | "em"
                | "rem"
                | "vh"
                | "vw"
                | "vmin"
                | "vmax"
                | "ch"
                | "ex"
                | "deg"
                | "rad"
                | "turn"
                | "s"
                | "ms"
                | "fr"
        ) {
            len + unit
        } else {
            len
        }
    } else {
        len + usize::from(grammar == Grammar::Python && text[len..].starts_with('j'))
    }
}

fn special_token(grammar: Grammar, line: &str, is_line_start: bool) -> Option<(usize, TokenKind)> {
    let byte = line.as_bytes()[0];
    let mut prefix = 1;
    let (kind, len) = match grammar {
        Grammar::Markup if line.starts_with('>') => return Some((1, TokenKind::Tag)),
        Grammar::Markup if line.starts_with("/>") => return Some((2, TokenKind::Tag)),
        Grammar::Markup if line.starts_with('<') => {
            if line
                .get(..9)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("<!doctype"))
            {
                return line[9..]
                    .find(['<', '>'])
                    .filter(|&end| line.as_bytes()[9 + end] == b'>')
                    .map(|end| (end + 10, TokenKind::Keyword));
            }
            let is_end_tag = line.starts_with("</");
            prefix += usize::from(is_end_tag);
            if !line
                .as_bytes()
                .get(prefix)
                .is_some_and(u8::is_ascii_alphabetic)
            {
                return None;
            }
            let len = ascii_prefix(&line[prefix..], |byte| is_word_byte(byte) || byte == b'-');
            if is_end_tag && let Some(rest) = line[prefix + len..].trim_start().strip_prefix('>') {
                return Some((line.len() - rest.len(), TokenKind::Tag));
            }
            (TokenKind::Tag, len)
        }
        Grammar::Css if matches!(byte, b'@' | b'.' | b'#' | b':' | b'-') => {
            if line.starts_with("--") || line.starts_with("::") {
                prefix = 2;
            }
            if byte == b'-' && prefix == 1 {
                return None;
            }
            let len = ascii_prefix(&line[prefix..], |byte| is_word_byte(byte) || byte == b'-');
            let kind = match byte {
                b'@' | b':' => TokenKind::Keyword,
                b'-' => TokenKind::Variable,
                b'#' if (3..=8).contains(&len)
                    && line[1..1 + len]
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit()) =>
                {
                    TokenKind::Constant
                }
                _ => TokenKind::Tag,
            };
            (kind, len)
        }
        Grammar::Shell if let Some(body) = line.strip_prefix("${") => {
            return body
                .find(['$', '}'])
                .filter(|&end| body.as_bytes()[end] == b'}')
                .map(|end| (end + 3, TokenKind::Variable));
        }
        Grammar::Shell | Grammar::Php | Grammar::Hack if byte == b'$' => {
            let len = ascii_prefix(&line[1..], is_word_byte);
            let len = if grammar == Grammar::Shell
                && line
                    .as_bytes()
                    .get(1)
                    .is_some_and(|byte| b"0123456789@#?*!$-".contains(byte))
            {
                1
            } else {
                len
            };
            (TokenKind::Variable, len)
        }
        Grammar::Rust
            if let Some(body) = line.strip_prefix("#[").or_else(|| line.strip_prefix("#![")) =>
        {
            return body
                .find(['#', ']'])
                .filter(|&end| body.as_bytes()[end] == b']')
                .map(|end| (line.len() - body.len() + end + 1, TokenKind::Constant));
        }
        Grammar::Swift if matches!(byte, b'@' | b'#') => {
            (TokenKind::Constant, ascii_prefix(&line[1..], is_word_byte))
        }
        Grammar::JavaScript | Grammar::Python | Grammar::Php | Grammar::Kotlin if byte == b'@' => (
            TokenKind::Constant,
            ascii_prefix(&line[1..], |byte| {
                is_word_byte(byte) || (grammar == Grammar::Python && byte == b'.')
            }),
        ),
        Grammar::Hack if line.starts_with("<<") => {
            prefix = 2;
            (TokenKind::Constant, ascii_prefix(&line[2..], is_word_byte))
        }
        Grammar::Yaml if line.starts_with("---") || line.starts_with("...") => {
            return Some((3, TokenKind::Keyword));
        }
        Grammar::Yaml if matches!(byte, b'&' | b'*') => {
            (TokenKind::Variable, ascii_prefix(&line[1..], is_word_byte))
        }
        Grammar::Yaml if line.starts_with("!!") => {
            prefix = 2;
            (TokenKind::Type, ascii_prefix(&line[2..], is_word_byte))
        }
        Grammar::Yaml if is_line_start && byte.is_ascii_alphabetic() => {
            let len = ascii_prefix(line, |byte| is_word_byte(byte) || b" ./-".contains(&byte));
            if !line[len..].starts_with(':') {
                return None;
            }
            return Some((line[..len].trim_end().len(), TokenKind::Property));
        }
        _ => return None,
    };
    (len != 0).then_some((prefix + len, kind))
}

fn markdown_token(line: &str, is_line_start: bool) -> Option<(usize, TokenKind)> {
    if is_line_start {
        let heading = ascii_prefix(line, |byte| byte == b'#');
        if matches!(heading, 1..=6) && line[heading..].starts_with(char::is_whitespace)
            || matches!(line, "---" | "***")
            || line
                .strip_prefix("```")
                .is_some_and(|info| info.bytes().all(is_word_byte))
        {
            return Some((line.len(), TokenKind::Keyword));
        }
        if line
            .strip_prefix('>')
            .is_some_and(|body| body.starts_with(char::is_whitespace))
        {
            return Some((line.len(), TokenKind::Comment));
        }
        if line.starts_with(['-', '*', '+']) && line[1..].starts_with(char::is_whitespace) {
            return Some((1, TokenKind::Operator));
        }
        let digits = ascii_prefix(line, |byte| byte.is_ascii_digit());
        if digits > 0
            && line[digits..]
                .strip_prefix('.')
                .is_some_and(|body| body.starts_with(char::is_whitespace))
        {
            return Some((digits + 1, TokenKind::Number));
        }
    }
    if let Some(body) = line.strip_prefix('`') {
        return body
            .find('`')
            .filter(|&end| end > 0)
            .map(|end| (end + 2, TokenKind::Constant));
    }
    if let Some(delimiter) = ["**", "*"]
        .into_iter()
        .find(|delimiter| line.starts_with(delimiter))
    {
        let width = delimiter.len();
        return line[width..]
            .find(delimiter)
            .filter(|&end| end > 0)
            .map(|end| (end + 2 * width, TokenKind::String));
    }
    if let Some(body) = line.strip_prefix('[') {
        // Stop at another opener so runs of unmatched brackets don't rescan the suffix.
        let end = body.find(['[', ']'])?;
        let destination = body[end..].strip_prefix("](")?;
        let end = destination.find(['[', ')'])?;
        if destination.as_bytes()[end] == b')' {
            return Some((
                line.len() - destination.len() + end + 1,
                TokenKind::Function,
            ));
        }
    }
    None
}
