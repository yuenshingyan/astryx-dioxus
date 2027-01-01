use std::borrow::Cow;
use std::fmt::{Display, Formatter};

use dioxus::prelude::*;

use super::define_theme::{
    InvalidThemeDefinition, ThemeIconFactories, ThemeTokenValue, ThemeTokens, validate_tokens,
    write_declarations,
};
use super::syntax::SyntaxThemeDefinition;
use super::theme_motion::{MotionCharacter, motion_tokens};
use crate::themes::neutral::icon_factory as neutral_icon_factory;
use crate::{IconFactory, InvalidIconName};

#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
use self::browser::use_root_theme_sync;

/// A named stylesheet-backed or runtime theme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeName {
    name: Cow<'static, str>,
    syntax: Option<Box<SyntaxThemeDefinition>>,
    runtime: Option<Box<RuntimeTheme>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct RuntimeTheme {
    tokens: ThemeTokens,
    motion: ThemeTokens,
    icons: Option<ThemeIconFactories>,
}

impl ThemeName {
    pub(super) const DEFAULT: Self = Self::builtin("default");

    /// Core token defaults.
    pub const CORE: Self = Self::builtin("core");
    /// Astryx brand overrides.
    pub const ASTRYX: Self = Self::builtin("astryx");
    /// Neutral palette and its original Lucide semantic icon catalog.
    pub const NEUTRAL: Self = Self::builtin("neutral");

    const fn builtin(name: &'static str) -> Self {
        Self {
            name: Cow::Borrowed(name),
            syntax: None,
            runtime: None,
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
            runtime: None,
        })
    }

    /// Defines CSS custom properties for a runtime theme. Values may be strings
    /// or `[light, dark]` pairs; use `.into()` to convert each value.
    pub fn define_theme<'a>(
        name: impl Into<String>,
        tokens: impl IntoIterator<Item = (&'a str, ThemeTokenValue)>,
    ) -> Result<Self, InvalidThemeDefinition> {
        let mut theme = Self::new(name).map_err(InvalidThemeDefinition::Name)?;
        theme.runtime = Some(Box::new(RuntimeTheme {
            tokens: validate_tokens(tokens)?,
            ..RuntimeTheme::default()
        }));
        Ok(theme)
    }

    /// Sets provider-local semantic and namespaced artwork factories.
    ///
    /// The nearest Theme's matching factory precedes global overrides and built-ins.
    /// Factories are pure synchronous functions, receive the resolved size (variant
    /// is currently None), and may intentionally return empty artwork. This bounded
    /// surface preserves Send/Sync; it does not store UI-thread nodes or closures,
    /// implement theme inheritance, root registration or component icon slots.
    /// Keys must be nonempty and contain no control characters.
    pub fn with_icon_factories(
        mut self,
        icons: impl IntoIterator<Item = (String, IconFactory)>,
    ) -> Result<Self, InvalidIconName> {
        let icons = ThemeIconFactories::new(icons)?;
        self.runtime.get_or_insert_default().icons = Some(icons);
        Ok(self)
    }

    pub(super) fn icon_factory(&self, name: &str) -> Option<IconFactory> {
        if let Some(icons) = self
            .runtime
            .as_ref()
            .and_then(|runtime| runtime.icons.as_ref())
        {
            return icons.get(name);
        }
        if self.name == "neutral" {
            return neutral_icon_factory(name);
        }
        None
    }

    /// Sets motion character and tempo. Finite tempos clamp to 0.75–1.5;
    /// nonfinite tempos leave duration tokens alone. Explicit tokens take precedence.
    pub fn with_motion(mut self, character: MotionCharacter, tempo: f64) -> Self {
        self.runtime.get_or_insert_default().motion = motion_tokens(character, tempo);
        self
    }

    /// Generates a scoped CSS rule for token overrides ahead of time. Ship the
    /// result alongside the core CSS and use [`Self::new`] with the same name
    /// to apply it without emitting inline token declarations at runtime.
    pub fn token_css(&self) -> String {
        let declarations = self.token_declarations();
        if declarations.is_empty() {
            return declarations;
        }
        format!(
            "[data-astryx-theme=\"{}\"] {{{declarations}}}\n",
            self.as_str()
        )
    }

    fn token_declarations(&self) -> String {
        let mut style = String::new();
        if let Some(runtime) = &self.runtime {
            write_declarations(&mut style, &runtime.motion);
            write_declarations(&mut style, &runtime.tokens);
        }
        style
    }

    pub(super) fn token_overrides(&self) -> impl Iterator<Item = (&str, &ThemeTokenValue)> {
        self.runtime.iter().flat_map(|runtime| {
            runtime
                .motion
                .iter()
                .chain(&runtime.tokens)
                .map(|(name, value)| (name.as_str(), value))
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

#[derive(Clone, PartialEq, Eq)]
pub(super) struct ThemeState {
    pub(super) theme: ThemeName,
    pub(super) mode: ThemeMode,
    pub(super) follows_preference: bool,
}

#[derive(Clone, Copy)]
pub(super) struct ThemeContext(pub(super) Signal<ThemeState>);

// Keep nesting separate from the theme-value context, as in upstream Theme.tsx.
#[derive(Clone, Copy)]
struct ThemeNestingContext;

/// Applies a theme to a subtree. The root provider also synchronizes its name
/// and mode to `<html>` and removes those attributes when it is removed.
/// Nested providers do not change `<html>`. Motion follows the system preference.
#[component]
pub fn Theme(theme: ThemeName, children: Element, #[props(default)] mode: ThemeMode) -> Element {
    let parent = try_consume_context::<ThemeContext>();
    let parent_forces = parent.is_some_and(|context| context.0.read().mode != ThemeMode::System);
    let follows_preference =
        parent_forces || parent.is_some_and(|context| context.0.read().follows_preference);
    let (data_mode, scheme) = match mode {
        ThemeMode::Light => (Some("light"), Some("light")),
        ThemeMode::Dark => (Some("dark"), Some("dark")),
        ThemeMode::System if parent_forces => (None, Some("light dark")),
        ThemeMode::System => (None, None),
    };
    let mut style = scheme.map_or_else(String::new, |scheme| format!("color-scheme:{scheme}"));
    if let Some(syntax) = &theme.syntax {
        if !style.is_empty() {
            style.push(';');
        }
        style.push_str(&syntax.declarations());
    }
    let tokens = theme.token_declarations();
    if !tokens.is_empty() {
        if !style.is_empty() && !style.ends_with(';') {
            style.push(';');
        }
        style.push_str(&tokens);
    }
    let style = (!style.is_empty()).then_some(style);
    let name = theme.as_str().to_owned();
    #[cfg(target_arch = "wasm32")]
    use_root_theme_sync(mode, name.clone());
    let state = ThemeState {
        theme,
        mode,
        follows_preference,
    };
    rsx! {
        div { class: "astryx-theme", "data-astryx-theme": name, "data-theme": data_mode,
            style,
            ThemeScope { state, {children} }
        }
    }
}

#[component]
fn ThemeScope(state: ThemeState, children: Element) -> Element {
    use_context_provider(|| ThemeNestingContext);
    let mut context = use_context_provider(|| ThemeContext(Signal::new(state.clone())));
    if *context.0.peek() != state {
        context.0.set(state);
    }
    children
}
