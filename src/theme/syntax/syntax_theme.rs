use dioxus::prelude::*;

use super::define_syntax_theme::SyntaxThemeDefinition;

/// Scopes syntax colors to its descendants without changing the page color scheme.
#[component]
pub fn SyntaxTheme(theme: SyntaxThemeDefinition, children: Element) -> Element {
    let style = theme.declarations();
    let name = theme.name.clone();
    rsx! {
        div { "data-astryx-syntax-theme": name, style,
            SyntaxThemeScope { theme, {children} }
        }
    }
}

#[derive(Clone, Copy)]
struct SyntaxThemeContext(Signal<SyntaxThemeDefinition>);

#[component]
fn SyntaxThemeScope(theme: SyntaxThemeDefinition, children: Element) -> Element {
    let mut context = use_context_provider(|| SyntaxThemeContext(Signal::new(theme.clone())));
    if *context.0.peek() != theme {
        context.0.set(theme);
    }
    children
}

impl SyntaxThemeDefinition {
    /// Reads and subscribes to the nearest regional syntax palette, if present.
    /// A paired token formats as CSS `light-dark()` for use in HTML or SVG.
    pub fn use_current() -> Option<Self> {
        try_consume_context::<SyntaxThemeContext>().map(|context| (context.0)())
    }
}
