// Adapted from Meta Astryx theme/{tokens,tokenReferences}.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. See THIRD_PARTY_NOTICES.md.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use self::mix::mix_srgb;
use super::component::ThemeName;
use super::define_theme::ThemeTokenValue;

mod mix;

static DEFAULTS: LazyLock<BTreeMap<&str, &str>> = LazyLock::new(|| {
    include_str!("token_defaults.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect()
});

/// An effective color scheme for token resolution, with System already resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolvedThemeMode {
    /// Selects light-mode token values.
    Light,
    /// Selects dark-mode token values.
    Dark,
}

/// Resolves the pinned defaults and optional Rust theme overrides for an explicit mode.
///
/// This is the standalone equivalent of Astryx's `resolveThemeTokens`. It needs
/// no Dioxus context or browser. It does not read stylesheets or local media
/// surfaces; for ordinary component styling, use CSS custom properties so the
/// browser can apply the cascade.
pub fn resolve_theme_tokens(
    theme: Option<&ThemeName>,
    mode: ResolvedThemeMode,
) -> BTreeMap<String, String> {
    let is_dark = mode == ResolvedThemeMode::Dark;
    let mut raw: BTreeMap<_, _> = DEFAULTS
        .iter()
        .map(|(&name, &value)| (name, select_branch(value, is_dark)))
        .collect();
    if let Some(theme) = theme {
        raw.extend(theme.token_overrides().map(|(name, value)| {
            let resolved = match value {
                ThemeTokenValue::Fixed(value) => select_branch(value, is_dark),
                ThemeTokenValue::LightDark(_) => value.resolve(is_dark),
            };
            (name, resolved)
        }));
    }
    let mut resolver = ReferenceResolver {
        raw: &raw,
        resolved: BTreeMap::new(),
        visiting: BTreeSet::new(),
    };
    for &name in raw.keys() {
        resolver.resolve(name);
    }
    resolver
        .resolved
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

fn select_branch(value: &str, is_dark: bool) -> &str {
    function_body(value.trim(), "light-dark(")
        .and_then(split_arguments)
        .map_or(value, |(light, dark)| if is_dark { dark } else { light })
}

struct ReferenceResolver<'a> {
    raw: &'a BTreeMap<&'a str, &'a str>,
    resolved: BTreeMap<&'a str, String>,
    visiting: BTreeSet<&'a str>,
}

impl<'a> ReferenceResolver<'a> {
    fn resolve(&mut self, name: &'a str) {
        if self.resolved.contains_key(name) {
            return;
        }
        self.visiting.insert(name);
        let value = self.substitute(self.raw[name]);
        self.visiting.remove(name);
        let value = replace_functions(&value, "color-mix(", &mut resolve_color_mix);
        self.resolved.insert(name, value);
    }

    fn substitute(&mut self, value: &'a str) -> String {
        replace_functions(value, "var(", &mut |body| {
            let (name, fallback) = split_arguments(body)
                .map_or((body.trim(), None), |(name, fallback)| {
                    (name, Some(fallback))
                });
            if self.visiting.contains(name) {
                return None;
            }
            if let Some((&name, _)) = self.raw.get_key_value(name) {
                self.resolve(name);
                return self.resolved.get(name).cloned();
            }
            fallback.map(|fallback| self.substitute(fallback))
        })
    }
}

fn resolve_color_mix(body: &str) -> Option<String> {
    let body = replace_functions(body, "color-mix(", &mut resolve_color_mix);
    let (space, rest) = split_arguments(&body)?;
    let (keyword, space) = space.split_once(char::is_whitespace)?;
    if keyword != "in" || !space.trim().eq_ignore_ascii_case("srgb") {
        return Some(format!("color-mix({body})"));
    }
    let (first, second) = split_arguments(rest)?;
    mix_srgb(first, second).or_else(|| Some(format!("color-mix({body})")))
}

fn function_body<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = value.strip_prefix(prefix)?;
    let close = top_level_index(rest, ')')?;
    (close + 1 == rest.len()).then(|| &rest[..close])
}

fn replace_functions<'a>(
    mut value: &'a str,
    prefix: &str,
    replace: &mut impl FnMut(&'a str) -> Option<String>,
) -> String {
    let mut output = String::with_capacity(value.len());
    while let Some(start) = value.find(prefix) {
        let body_start = start + prefix.len();
        let Some(close) = top_level_index(&value[body_start..], ')') else {
            break;
        };
        let end = body_start + close;
        output.push_str(&value[..start]);
        if let Some(replacement) = replace(&value[body_start..end]) {
            output.push_str(&replacement);
        } else {
            output.push_str(&value[start..=end]);
        }
        value = &value[end + 1..];
    }
    output.push_str(value);
    output
}

fn split_arguments(input: &str) -> Option<(&str, &str)> {
    let separator = top_level_index(input, ',')?;
    Some((input[..separator].trim(), input[separator + 1..].trim()))
}

fn top_level_index(input: &str, needle: char) -> Option<usize> {
    let mut quote = None;
    let mut is_escaped = false;
    let mut depth = 0usize;
    for (index, character) in input.char_indices() {
        match quote {
            Some(_) if is_escaped => is_escaped = false,
            Some(_) if character == '\\' => is_escaped = true,
            Some(current) if character == current => quote = None,
            Some(_) => (),
            None if depth == 0 && character == needle => return Some(index),
            None => match character {
                '\'' | '"' => quote = Some(character),
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                _ => (),
            },
        }
    }
    None
}
