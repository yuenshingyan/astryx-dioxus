// Adapted from Meta Astryx theme/useTheme.ts at 476a3153417dbf75c565f7df05b0784e94ddd59e.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::dioxus_core::{Runtime, Task};
use dioxus::prelude::*;

use super::component::{ThemeContext, ThemeMode, ThemeName};
use super::theme_registry::get_registered_theme;
use super::tokens::{ResolvedThemeMode, resolve_theme_tokens};
use crate::IconRequest;

pub(crate) enum IconThemeLookup {
    Unscoped,
    Provider(ThemeName),
    Root,
}

pub(crate) fn current_icon_theme_lookup() -> IconThemeLookup {
    if Runtime::try_current()
        .and_then(|runtime| runtime.try_current_scope_id())
        .is_none()
    {
        return IconThemeLookup::Unscoped;
    }
    match try_consume_context::<ThemeContext>() {
        Some(context) => IconThemeLookup::Provider(context.0.read().theme.clone()),
        None => IconThemeLookup::Root,
    }
}

pub(crate) fn use_theme_definition(is_enabled: bool) -> Option<ThemeName> {
    let source = if is_enabled {
        current_icon_theme_lookup()
    } else {
        IconThemeLookup::Unscoped
    };
    let root_name = use_root_theme_name(matches!(&source, IconThemeLookup::Root));
    match source {
        IconThemeLookup::Provider(theme) => Some(theme),
        IconThemeLookup::Root => root_name.and_then(|name| get_registered_theme(&name)),
        IconThemeLookup::Unscoped => None,
    }
}

pub(crate) fn use_root_icon_theme_definition() -> Option<ThemeName> {
    use_root_theme_name(true).and_then(|name| get_registered_theme(&name))
}

pub(crate) fn resolve_theme_icon(
    theme: Option<&ThemeName>,
    name: &str,
    request: IconRequest,
) -> Option<Element> {
    Some(theme?.icon_factory(name)?(request))
}

/// The active theme and effective scheme for consumers that cannot use CSS variables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedTheme {
    theme: Rc<ThemeName>,
    is_dark: bool,
    tokens: Rc<BTreeMap<String, String>>,
}

impl ResolvedTheme {
    /// Name of the nearest provider's theme, or `default` outside a provider.
    pub fn name(&self) -> &str {
        self.theme.as_str()
    }

    /// Effective scheme, either Light or Dark, using Light before browser resolution.
    pub fn mode(&self) -> ThemeMode {
        if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    }

    /// Returns the resolved CSS value for a known token.
    pub fn token(&self, name: &str) -> Option<&str> {
        self.tokens.get(name).map(String::as_str)
    }

    /// Default tokens merged with the active Rust theme's runtime overrides.
    /// The map is shared across renders until the theme or effective mode changes.
    pub fn tokens(&self) -> &BTreeMap<String, String> {
        &self.tokens
    }
}

impl ThemeName {
    /// Reads only the active theme name, without resolving tokens or color mode.
    ///
    /// Uses the nearest [`Theme`](super::Theme) provider, otherwise follows
    /// `<html data-astryx-theme>` once mounted. `None` means no name is available,
    /// not a theme named `default`. Without a provider, SSR returns `None`.
    pub fn use_theme_name() -> Option<String> {
        let context = try_consume_context::<ThemeContext>();
        let root_name = use_root_theme_name(context.is_none());
        match context {
            Some(context) => Some(context.0.read().theme.as_str().into()),
            None => root_name,
        }
    }

    /// Reads programmatic token values from the nearest provider or the default theme.
    /// System mode follows the browser's effective scheme once mounted.
    /// The option is retained for compatibility and now always contains a theme.
    pub fn use_theme() -> Option<ResolvedTheme> {
        let context = try_consume_context::<ThemeContext>();
        let source = use_memo(move || {
            let Some(context) = context else {
                return Some(SystemSource::Root);
            };
            let state = context.0.read();
            match state.mode {
                ThemeMode::Light | ThemeMode::Dark => None,
                ThemeMode::System if state.follows_preference => Some(SystemSource::Preference),
                ThemeMode::System => Some(SystemSource::Page),
            }
        });
        let browser = use_system_scheme(source);
        let state = context.as_ref().map(|context| context.0.read());
        let default = ThemeName::DEFAULT;
        let theme = state.as_ref().map_or(&default, |state| &state.theme);
        let is_dark = match state.as_ref().map_or(ThemeMode::System, |state| state.mode) {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => {
                browser.is_some_and(|(observed, is_dark)| Some(observed) == source() && is_dark)
            }
        };
        // Key the cache on source values, not on the map's value equality or on
        // the browser observation used to derive the effective mode.
        let cache = use_hook(|| Rc::new(RefCell::new(None::<ResolvedTheme>)));
        let mut cached = cache.borrow_mut();
        if let Some(previous) = cached.as_ref()
            && previous.theme.as_ref() == theme
            && previous.is_dark == is_dark
        {
            return Some(previous.clone());
        }
        let mode = if is_dark {
            ResolvedThemeMode::Dark
        } else {
            ResolvedThemeMode::Light
        };
        let next = ResolvedTheme {
            theme: Rc::new(theme.clone()),
            is_dark,
            tokens: Rc::new(resolve_theme_tokens(Some(theme), mode)),
        };
        *cached = Some(next.clone());
        Some(next)
    }
}

fn use_root_theme_name(should_watch: bool) -> Option<String> {
    let mut name = use_signal(|| None);
    let mut watched = use_signal(|| should_watch);
    if *watched.peek() != should_watch {
        watched.set(should_watch);
    }
    let mut controller = use_signal(|| None::<(document::Eval, Task)>);
    use_effect(move || {
        let should_watch = watched();
        let previous = *controller.peek();
        if let Some((eval, task)) = previous {
            let _ = eval.send(());
            task.cancel();
            controller.set(None);
        }
        name.set(None);
        if !should_watch {
            return;
        }
        let mut eval = document::eval(include_str!("root_theme_name.js"));
        let task = spawn(async move {
            while let Ok(next) = eval.recv::<Option<String>>().await {
                if *name.peek() != next {
                    name.set(next);
                }
            }
        });
        controller.set(Some((eval, task)));
    });
    use_drop(move || {
        if let Some((eval, task)) = *controller.peek() {
            let _ = eval.send(());
            task.cancel();
        }
    });
    if should_watch { name() } else { None }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SystemSource {
    Root,
    Page,
    Preference,
}

impl SystemSource {
    fn as_str(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Page => "page",
            Self::Preference => "preference",
        }
    }
}

fn use_system_scheme(source: Memo<Option<SystemSource>>) -> Option<(SystemSource, bool)> {
    let mut browser = use_signal(|| None);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_effect(move || {
        let previous = *controller.peek();
        if let Some(eval) = previous {
            let _ = eval.send(());
            controller.set(None);
        }
        browser.set(None);
        let Some(source) = source() else {
            return;
        };
        let mut eval = document::eval(include_str!("use_theme.js"));
        if eval.send(source.as_str()).is_err() {
            return;
        }
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(is_dark) = eval.recv::<bool>().await {
                browser.set(Some((source, is_dark)));
            }
        });
    });
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    browser()
}
