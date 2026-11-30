use std::borrow::Cow;
use std::fmt::{Display, Formatter};

use dioxus::prelude::*;

use super::syntax::SyntaxThemeDefinition;

/// Name of a theme supplied by the application stylesheet, with optional syntax colors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeName {
    name: Cow<'static, str>,
    syntax: Option<Box<SyntaxThemeDefinition>>,
}

impl ThemeName {
    /// Core token defaults.
    pub const CORE: Self = Self::builtin("core");
    /// Astryx brand overrides.
    pub const ASTRYX: Self = Self::builtin("astryx");
    /// Neutral palette overrides.
    pub const NEUTRAL: Self = Self::builtin("neutral");

    const fn builtin(name: &'static str) -> Self {
        Self {
            name: Cow::Borrowed(name),
            syntax: None,
        }
    }

    /// Validates a theme identifier without rewriting it.
    pub fn new(name: impl Into<String>) -> Result<Self, InvalidThemeName> {
        let name = name.into();
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(InvalidThemeName);
        }
        Ok(Self {
            name: Cow::Owned(name),
            syntax: None,
        })
    }

    /// Sets the default syntax colors for the entire [`Theme`] scope.
    /// A closer [`SyntaxTheme`](super::SyntaxTheme) or per-block override takes precedence.
    pub fn with_syntax(mut self, syntax: SyntaxThemeDefinition) -> Self {
        self.syntax = Some(Box::new(syntax));
        self
    }

    /// The name reflected on the theme scope.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

/// An invalid stylesheet theme identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidThemeName;
impl Display for InvalidThemeName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(
            "Expected a nonempty theme name of ASCII letters, digits, hyphens, or underscores",
        )
    }
}
impl std::error::Error for InvalidThemeName {}

/// Color scheme for a theme subtree.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy)]
struct ThemeModeContext(Signal<ThemeMode>);

/// Applies a stylesheet-backed theme to a subtree without changing the document root.
#[component]
pub fn Theme(theme: ThemeName, children: Element, #[props(default)] mode: ThemeMode) -> Element {
    let parent_mode = try_consume_context::<ThemeModeContext>().map(|context| (context.0)());
    let (data_mode, scheme) = match mode {
        ThemeMode::Light => (Some("light"), Some("light")),
        ThemeMode::Dark => (Some("dark"), Some("dark")),
        ThemeMode::System if matches!(parent_mode, Some(ThemeMode::Light | ThemeMode::Dark)) => {
            (None, Some("light dark"))
        }
        ThemeMode::System => (None, None),
    };
    let style = match (scheme, &theme.syntax) {
        (Some(scheme), Some(syntax)) => {
            Some(format!("color-scheme:{scheme};{}", syntax.declarations()))
        }
        (Some(scheme), None) => Some(format!("color-scheme:{scheme}")),
        (None, Some(syntax)) => Some(syntax.declarations()),
        (None, None) => None,
    };
    rsx! {
        div { class: "astryx-theme", "data-astryx-theme": theme.as_str(), "data-theme": data_mode,
            style,
            ThemeScope { mode, {children} }
        }
    }
}

#[component]
fn ThemeScope(mode: ThemeMode, children: Element) -> Element {
    let mut context = use_context_provider(|| ThemeModeContext(Signal::new(mode)));
    if *context.0.peek() != mode {
        context.0.set(mode);
    }
    children
}
