use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, Icon, SizeValue, SpacingStep,
    Text, Theme, ThemeMode, ThemeName,
};

// The Apply example links a stylesheet-backed theme; no runtime tokens are needed.
const STATIC_FOREST: &str = r#"
[data-astryx-theme="forest-static-docs"] {
  --color-accent: light-dark(#15803D, #86EFAC);
  --color-background-card: light-dark(#FFFFFF, #0F3D24);
  --color-text-primary: light-dark(#052E16, #DCFCE7);
  --color-text-secondary: light-dark(#166534, #BBF7D0);
  --color-border: light-dark(#BBF7D0, #15803D66);
}
"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PreviewTheme {
    Warm,
    Forest,
}

impl PreviewTheme {
    fn label(self) -> &'static str {
        match self {
            Self::Warm => "Warm",
            Self::Forest => "Forest",
        }
    }
}

#[component]
pub(super) fn ThemeExamples() -> Element {
    let warm = ThemeName::define_theme(
        "warm-docs",
        [
            ("--color-accent", ["#D97706", "#FBBF24"].into()),
            ("--color-background-surface", ["#FFF7ED", "#1F1300"].into()),
            ("--color-background-card", ["#FFFBEB", "#2A1A05"].into()),
            ("--color-text-primary", ["#3B2F15", "#FEF3C7"].into()),
            ("--color-text-secondary", ["#92400E", "#FCD34D"].into()),
            ("--color-border", ["#FED7AA", "#92400E66"].into()),
            ("--radius-container", "20px".into()),
        ],
    )?;
    let forest = ThemeName::define_theme(
        "forest-docs",
        [
            ("--color-accent", ["#15803D", "#86EFAC"].into()),
            ("--color-background-surface", ["#F0FDF4", "#052E16"].into()),
            ("--color-background-card", ["#FFFFFF", "#0F3D24"].into()),
            ("--color-text-primary", ["#052E16", "#DCFCE7"].into()),
            ("--color-text-secondary", ["#166534", "#BBF7D0"].into()),
            ("--color-border", ["#BBF7D0", "#15803D66"].into()),
            ("--radius-container", "8px".into()),
        ],
    )?;
    let ocean = ThemeName::define_theme(
        "ocean",
        [
            ("--color-accent", ["#0077B6", "#48CAE4"].into()),
            ("--color-background-surface", ["#F0F8FF", "#0A1628"].into()),
            ("--color-text-primary", ["#0A1317", "#FFFFFF"].into()),
            ("--radius-container", "16px".into()),
        ],
    )?;
    let harbor = ThemeName::define_theme(
        "harbor",
        [
            ("--color-accent", ["#1D4ED8", "#93C5FD"].into()),
            ("--color-background-card", ["#FFFFFF", "#0F172A"].into()),
            ("--color-text-primary", ["#0F172A", "#E2E8F0"].into()),
        ],
    )?;
    rsx! {
        section { id: "theme-examples",
            h2 { "Theme" }
            style { {STATIC_FOREST} }
            section { id: "theme-apply",
                h3 { "Theme — Apply Theme" }
                Theme { theme: ThemeName::new("forest-static-docs")?,
                    Card {
                        h4 { "Forest workspace" }
                        p { "Wrap any subtree to apply a theme locally." }
                        Button { label: "Create project" }
                    }
                }
            }
            section { id: "theme-nested",
                h3 { "Theme — Nested Theme" }
                Theme { theme: warm.clone(),
                    Card {
                        h4 { "Outer Warm theme" }
                        p { "The parent section uses Warm." }
                        Theme { theme: forest.clone(),
                            Card {
                                p { "Nested Forest section" }
                                Button { label: "Nested action", size: ButtonSize::Small }
                            }
                        }
                    }
                }
            }
            ThemeShowcase { warm: warm.clone(), forest: forest.clone() }
            ThemeSwitcher { warm, forest }
            section { id: "theme-ocean",
                h3 { "defineTheme — Ocean" }
                Theme { theme: ocean.clone(),
                    div { style: "background:var(--color-background-surface);border-radius:var(--radius-container);padding:var(--spacing-4)",
                        p { "Ocean workspace" }
                        Button { label: "Get started" }
                    }
                }
            }
            section { id: "theme-token-values",
                h3 { "useTheme — Token Values" }
                DefaultThemeReadout {}
                Theme { theme: ocean, ThemeChart {} }
            }
            section { id: "theme-active-name",
                h3 { "useThemeName — Active theme" }
                Theme { theme: harbor,
                    Card { width: SizeValue::from(280), padding: SpacingStep::Four,
                        ActiveThemeName {}
                    }
                }
            }
            section { id: "theme-name-identity",
                h3 { "useThemeName — Semantic icon selection" }
                p { "Outside a Theme provider, the Saved icon reads the name on the document root." }
                SavedStatus {}
            }
            Theme { theme: ThemeName::NEUTRAL, mode: ThemeMode::Dark,
                Theme { theme: ThemeName::CORE,
                    div { id: "theme-system-in-dark", "Nested system scheme" }
                }
            }
        }
    }
}

#[component]
fn ThemeShowcase(warm: ThemeName, forest: ThemeName) -> Element {
    let mut is_dark = use_signal(|| false);
    let mode = if is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    rsx! {
        section { id: "theme-distinct",
            h3 { "Theme — Distinct Themes" }
            Button { label: "Switch preview scheme", onclick: move |_| is_dark.toggle() }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,240px),1fr));gap:var(--spacing-3)",
                Theme { theme: warm, mode, ThemeCard { label: "Warm" } }
                Theme { theme: forest, mode, ThemeCard { label: "Forest" } }
            }
        }
    }
}

#[component]
fn ThemeSwitcher(warm: ThemeName, forest: ThemeName) -> Element {
    let mut selection = use_signal(|| PreviewTheme::Warm);
    let selected = selection();
    let theme = match selected {
        PreviewTheme::Warm => warm,
        PreviewTheme::Forest => forest,
    };
    let label = selected.label();
    rsx! {
        section { id: "theme-switcher",
            h3 { "Theme — Switch Themes" }
            label { "Theme "
                select { value: label, onchange: move |event| match event.value().as_str() {
                    "Warm" => selection.set(PreviewTheme::Warm),
                    "Forest" => selection.set(PreviewTheme::Forest),
                    _ => (),
                },
                    option { value: "Warm", "Warm" }
                    option { value: "Forest", "Forest" }
                }
            }
            Theme { theme,
                Card {
                    h4 { "{label} preview" }
                    p { "Switching the theme object updates the tokens below the provider." }
                    Button { label: "Save changes" }
                }
            }
        }
    }
}

#[component]
fn ThemeCard(label: &'static str) -> Element {
    rsx! {
        Card {
            h4 { "{label}" }
            Badge { label: "Active", variant: BadgeVariant::SUCCESS }
            p { "The same content inherits the provider’s colors and radius." }
            Button { label: "Primary", size: ButtonSize::Small }
            Button { label: "Secondary", size: ButtonSize::Small, variant: ButtonVariant::Secondary }
            Button { label: "Ghost", size: ButtonSize::Small, variant: ButtonVariant::Ghost }
        }
    }
}

#[component]
fn ThemeChart() -> Element {
    let Some(theme) = ThemeName::use_theme() else {
        return rsx! {};
    };
    let name = theme.name();
    let mode = if theme.mode() == ThemeMode::Dark {
        "dark"
    } else {
        "light"
    };
    let series = theme
        .token("--color-data-categorical-blue")
        .unwrap_or_default();
    let benchmark = theme.token("--color-data-neutral").unwrap_or_default();
    let text = theme.token("--color-text-primary").unwrap_or_default();
    rsx! {
        Card {
            p { id: "theme-chart-mode", "{name} · {mode}" }
            svg { width: "300", height: "120", view_box: "0 0 300 120", role: "img", "aria-label": "Themed bar chart",
                rect { x: "24", y: "20", width: "64", height: "80", rx: "8", fill: series }
                rect { x: "118", y: "48", width: "64", height: "52", rx: "8", fill: benchmark }
                rect { x: "212", y: "32", width: "64", height: "68", rx: "8", fill: series, opacity: "0.72" }
                text { x: "24", y: "114", fill: text, font_size: "12", "Resolved token values" }
            }
            code { "--color-data-categorical-blue: {series}" }
        }
    }
}

#[component]
fn DefaultThemeReadout() -> Element {
    let Some(theme) = ThemeName::use_theme() else {
        return rsx! {};
    };
    let name = theme.name();
    let mode = if theme.mode() == ThemeMode::Dark {
        "dark"
    } else {
        "light"
    };
    rsx! { p { id: "theme-default-value", "Outside Theme: {name} · {mode}" } }
}

#[component]
fn ActiveThemeName() -> Element {
    let name = ThemeName::use_theme_name();
    rsx! { Text { id: "theme-name-value", {name.as_deref().unwrap_or("No theme")} } }
}

#[component]
fn SavedStatus() -> Element {
    let name = ThemeName::use_theme_name();
    let icon = match name.as_deref() {
        Some("harbor") => "success",
        _ => "check",
    };
    rsx! {
        p { id: "theme-name-saved", Icon { icon } " Saved" }
        p { "Document theme: " span { id: "theme-name-root", {name.as_deref().unwrap_or("No theme")} } }
    }
}
