// Adapted from Meta Astryx theme/useTheme.ts at 476a3153417dbf75c565f7df05b0784e94ddd59e.

use dioxus::prelude::*;

use super::component::{ThemeContext, ThemeMode, ThemeName};

/// The active theme and effective scheme for consumers that cannot use CSS variables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedTheme {
    theme: ThemeName,
    is_dark: bool,
}

impl ResolvedTheme {
    /// Name of the nearest provider's theme.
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

    /// Returns a declared runtime token with its light/dark branch selected.
    /// CSS references and stylesheet-only tokens are not evaluated here.
    pub fn token(&self, name: &str) -> Option<&str> {
        self.theme.token(name, self.is_dark)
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

    /// Reads the nearest provider's declared runtime values for the effective mode.
    /// In System mode, follows the browser's scheme once mounted.
    pub fn use_theme() -> Option<ResolvedTheme> {
        let context = try_consume_context::<ThemeContext>();
        let source = use_memo(move || {
            let context = context?;
            let state = context.0.read();
            match state.mode {
                ThemeMode::Light | ThemeMode::Dark => None,
                ThemeMode::System if state.follows_preference => Some(SystemSource::Preference),
                ThemeMode::System => Some(SystemSource::Page),
            }
        });
        let browser = use_system_scheme(source);
        let context = context?;
        let state = context.0.read();
        let is_dark = match state.mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => {
                browser.is_some_and(|(observed, is_dark)| Some(observed) == source() && is_dark)
            }
        };
        Some(ResolvedTheme {
            theme: state.theme.clone(),
            is_dark,
        })
    }
}

fn use_root_theme_name(should_watch: bool) -> Option<String> {
    let mut name = use_signal(|| None);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_effect(move || {
        if !should_watch {
            return;
        }
        let mut eval = document::eval(include_str!("root_theme_name.js"));
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(next) = eval.recv::<Option<String>>().await {
                if *name.peek() != next {
                    name.set(next);
                }
            }
        });
    });
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    if should_watch { name() } else { None }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SystemSource {
    Page,
    Preference,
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
        if eval.send(source == SystemSource::Page).is_err() {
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
