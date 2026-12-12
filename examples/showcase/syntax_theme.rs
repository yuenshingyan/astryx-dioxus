use dioxus::prelude::*;

use astryx_dioxus::{
    Button, CodeBlockHighlightMode, CodeBlockOptions, CodeBlockProps, CodeBlockWithLanguage,
    CodeBlockWithOptions, SpacingStep, SyntaxColor, SyntaxTheme, SyntaxThemeDefinition,
    SyntaxThemePreset, SyntaxTokenValue, Text, TextColor, TextType, TextWeight, Theme, ThemeMode,
    ThemeName, VStack,
};

const COMPACT_CODE: &str =
    "async function save() {\n  await api.update(values);\n  toast.show('Saved');\n}";
const DARK_CODE: &str = "function greet(name: string) {\n  return `Hello, ${name}!`;\n}";
const LIGHT_CODE: &str =
    "const status = response.ok ? 'success' : 'error';\nconsole.log({status});";

#[component]
fn SyntaxThemeShowcase() -> Element {
    rsx! {
        SyntaxTheme { theme: SyntaxThemePreset::OneDarkPro.definition(),
            VStack { gap: SpacingStep::Two, style: "inline-size:360px;max-inline-size:100%",
                Text { text_type: TextType::SUPPORTING, weight: TextWeight::Bold, color: TextColor::SECONDARY,
                    "One Dark Pro preset"
                }
                CodeBlockWithLanguage { language: "tsx", block: CodeBlockProps::builder().code(COMPACT_CODE).build() }
            }
        }
    }
}

#[component]
fn SyntaxThemeDarkPreset() -> Element {
    rsx! {
        SyntaxTheme { theme: SyntaxThemePreset::Dracula.definition(),
            CodeBlockWithLanguage {
                language: "tsx",
                block: CodeBlockProps::builder().code(DARK_CODE).title("Dracula preset".to_owned()).build(),
            }
        }
    }
}

#[component]
fn SyntaxThemeLightPreset() -> Element {
    rsx! {
        SyntaxTheme { theme: SyntaxThemePreset::GitHubLight.definition(),
            CodeBlockWithLanguage {
                language: "tsx",
                block: CodeBlockProps::builder().code(LIGHT_CODE).title("GitHub Light preset".to_owned()).build(),
            }
        }
    }
}

#[component]
fn SyntaxThemeHookUsage() -> Element {
    rsx! { SyntaxTheme { theme: SyntaxThemePreset::GitHubLight.definition(), Keyword {} } }
}

#[component]
fn Keyword() -> Element {
    let Some(color) = SyntaxThemeDefinition::use_current()
        .and_then(|theme| theme.token("keyword").map(ToString::to_string))
    else {
        return rsx! {};
    };
    rsx! {
        svg { width: "120", height: "40", role: "img", "aria-label": "Keyword color",
            text { x: "0", y: "28", "direction": "ltr", fill: color, font_size: "24", "const" }
        }
    }
}

#[component]
fn ScopeSample(
    label: &'static str,
    #[props(default)] syntax: Option<SyntaxThemeDefinition>,
) -> Element {
    rsx! {
        CodeBlockWithOptions {
            language: "tsx",
            block: CodeBlockProps::builder().code("const answer = 42;").title(label.to_owned()).build(),
            options: CodeBlockOptions {
                highlight_mode: CodeBlockHighlightMode::Spans,
                syntax_theme: syntax,
                ..CodeBlockOptions::default()
            },
        }
    }
}

const TOKEN_ROLES: [&str; 14] = [
    "keyword",
    "string",
    "comment",
    "number",
    "function",
    "type",
    "variable",
    "operator",
    "constant",
    "tag",
    "attribute",
    "property",
    "punctuation",
    "background",
];

#[component]
fn CustomTokenSamples() -> Element {
    let fixed = SyntaxThemeDefinition::new(
        "custom-fixed",
        std::array::from_fn(|index| {
            SyntaxTokenValue::Color(
                SyntaxColor::new(format!("rgb({} 20 30)", index + 1))
                    .unwrap_or_else(|_| unreachable!("sample color is valid")),
            )
        }),
    );
    let paired = SyntaxThemeDefinition::new(
        "custom-paired",
        std::array::from_fn(|index| SyntaxTokenValue::LightDark {
            light: SyntaxColor::new(format!("rgb({} 20 30)", index + 1))
                .unwrap_or_else(|_| unreachable!("sample color is valid")),
            dark: SyntaxColor::new(format!("rgb({} 40 50)", index + 101))
                .unwrap_or_else(|_| unreachable!("sample color is valid")),
        }),
    );
    rsx! {
        div { id: "syntax-custom-tokens",
            h4 { "Custom fixed and adaptive token colors" }
            for theme in [fixed, paired] {
                SyntaxTheme { theme,
                    div {
                        for role in TOKEN_ROLES {
                            span {
                                "data-custom-syntax-role": role,
                                style: "color:var(--color-syntax-{role});margin-inline-end:8px",
                                "{role}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SyntaxThemeScopes() -> Element {
    let mut is_dark = use_signal(|| false);
    let mode = if is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let mut colors = SyntaxThemePreset::GitHubLight.definition().colors;
    colors[0] = SyntaxTokenValue::LightDark {
        light: SyntaxColor::new("#0064e0")?,
        dark: SyntaxColor::new("#2694fe")?,
    };
    colors[13] = SyntaxTokenValue::LightDark {
        light: SyntaxColor::new("#ffffff")?,
        dark: SyntaxColor::new("#e6edf3")?,
    };
    let theme = ThemeName::CORE.with_syntax(SyntaxThemeDefinition::new("adaptive-docs", colors));
    rsx! {
        div { id: "syntax-theme-scopes",
            h3 { "Theme-wide, regional, and per-block syntax colors" }
            Button { label: "Switch syntax preview scheme", onclick: move |_| is_dark.toggle() }
            Theme { theme, mode,
                div { id: "syntax-default", ScopeSample { label: "Theme default" } }
                SyntaxTheme { theme: SyntaxThemePreset::Dracula.definition(),
                    div { id: "syntax-region", ScopeSample { label: "Regional override" } }
                    div { id: "syntax-single",
                        ScopeSample { label: "Single-block override", syntax: SyntaxThemePreset::Nord.definition() }
                    }
                    div { id: "syntax-region-sibling", ScopeSample { label: "Regional sibling" } }
                }
                div { id: "syntax-default-sibling", ScopeSample { label: "Theme-default sibling" } }
                CustomTokenSamples {}
            }
        }
    }
}

#[component]
pub(super) fn SyntaxThemeExamples() -> Element {
    rsx! {
        section { id: "syntax-theme-examples",
            h2 { "SyntaxTheme" }
            div { id: "syntax-theme-presets",
                h3 { "SyntaxTheme — Compact Preset" }
                SyntaxThemeShowcase {}
                h3 { "SyntaxTheme — Dark Preset" }
                SyntaxThemeDarkPreset {}
                h3 { "SyntaxTheme — Light Preset" }
                SyntaxThemeLightPreset {}
            }
            h3 { "useSyntaxTheme — Keyword color" }
            SyntaxThemeHookUsage {}
            SyntaxThemeScopes {}
        }
    }
}
