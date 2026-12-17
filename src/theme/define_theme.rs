// Adapted from Meta Astryx theme/defineTheme.ts at 476a3153417dbf75c565f7df05b0784e94ddd59e.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::sync::Arc;

use super::component::InvalidThemeName;
use crate::InvalidIconName;
use crate::icon::global_icon_registry::{IconFactory, validated_entries};

pub(super) type ThemeTokens = BTreeMap<String, ThemeTokenValue>;

/// Provider-local factory identity; no virtual nodes or UI-thread closures are
/// stored in ThemeName, preserving its Send/Sync contract.
#[derive(Clone)]
pub(super) struct ThemeIconFactories(Arc<BTreeMap<String, IconFactory>>);

impl ThemeIconFactories {
    pub(super) fn new(
        icons: impl IntoIterator<Item = (String, IconFactory)>,
    ) -> Result<Self, InvalidIconName> {
        Ok(Self(Arc::new(
            validated_entries(icons)?.into_iter().collect(),
        )))
    }

    pub(super) fn get(&self, name: &str) -> Option<IconFactory> {
        self.0.get(name).copied()
    }
}

impl PartialEq for ThemeIconFactories {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ThemeIconFactories {}

impl fmt::Debug for ThemeIconFactories {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ThemeIconFactories")
            .field("keys", &self.0.keys())
            .finish()
    }
}

/// A mode-independent CSS value or values in light, dark order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeTokenValue {
    /// The same value in both modes.
    Fixed(String),
    /// One value per color scheme, light first.
    LightDark([String; 2]),
}

impl From<&str> for ThemeTokenValue {
    fn from(value: &str) -> Self {
        Self::Fixed(value.into())
    }
}

impl From<String> for ThemeTokenValue {
    fn from(value: String) -> Self {
        Self::Fixed(value)
    }
}

impl<T: Into<String>> From<[T; 2]> for ThemeTokenValue {
    fn from(values: [T; 2]) -> Self {
        Self::LightDark(values.map(Into::into))
    }
}

impl ThemeTokenValue {
    pub(super) fn resolve(&self, is_dark: bool) -> &str {
        match self {
            Self::Fixed(value) => value,
            Self::LightDark([light, dark]) => {
                if is_dark {
                    dark
                } else {
                    light
                }
            }
        }
    }
}

/// A runtime theme could not be serialized as CSS declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidThemeDefinition {
    /// The theme identifier is invalid.
    Name(InvalidThemeName),
    /// The key is not a supported CSS custom property name.
    TokenName(String),
    /// The value is not a single declaration value for this token.
    TokenValue(String),
}

impl fmt::Display for InvalidThemeDefinition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(error) => fmt::Display::fmt(error, formatter),
            Self::TokenName(name) => write!(
                formatter,
                "Expected a --prefixed CSS property name; got {name:?}"
            ),
            Self::TokenValue(name) => write!(
                formatter,
                "Expected a single CSS declaration value for {name}"
            ),
        }
    }
}

impl std::error::Error for InvalidThemeDefinition {}

pub(super) fn validate_tokens<'a>(
    tokens: impl IntoIterator<Item = (&'a str, ThemeTokenValue)>,
) -> Result<ThemeTokens, InvalidThemeDefinition> {
    tokens
        .into_iter()
        .map(|(name, value)| {
            if !name.strip_prefix("--").is_some_and(|suffix| {
                !suffix.is_empty()
                    && suffix
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            }) {
                return Err(InvalidThemeDefinition::TokenName(name.into()));
            }
            let is_valid = match &value {
                ThemeTokenValue::Fixed(value) => is_declaration_value(value, true),
                ThemeTokenValue::LightDark(pair) => {
                    pair.iter().all(|value| is_declaration_value(value, false))
                }
            };
            if !is_valid {
                return Err(InvalidThemeDefinition::TokenValue(name.into()));
            }
            Ok((name.into(), value))
        })
        .collect()
}

fn is_declaration_value(value: &str, allows_comma: bool) -> bool {
    // Values are inserted into both a style attribute and standalone CSS. Keep
    // the declaration boundary intact, including each branch of light-dark().
    if value.trim().is_empty()
        || value.contains("/*")
        || value.contains("*/")
        || value.chars().any(|ch| {
            ch.is_control() || matches!(ch, ';' | '{' | '}' | '<' | '>' | '!' | '\\' | '[' | ']')
        })
    {
        return false;
    }
    let mut quote = None;
    let mut depth = 0;
    for ch in value.chars() {
        match (quote, ch) {
            (Some(open), close) if open == close => quote = None,
            (Some(_), _) => (),
            (None, '\'' | '"') => quote = Some(ch),
            (None, '(') => depth += 1,
            (None, ')') if depth > 0 => depth -= 1,
            (None, ')') => return false,
            (None, ',') if depth == 0 && !allows_comma => return false,
            _ => (),
        }
    }
    quote.is_none() && depth == 0
}

pub(super) fn write_declarations(style: &mut String, tokens: &ThemeTokens) {
    for (name, value) in tokens {
        match value {
            ThemeTokenValue::Fixed(value) => {
                let _ = write!(style, "{name}:{value};");
            }
            ThemeTokenValue::LightDark([light, dark]) => {
                let _ = write!(style, "{name}:light-dark({light}, {dark});");
            }
        }
    }
}
