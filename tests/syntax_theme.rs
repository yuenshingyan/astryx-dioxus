use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    SyntaxColor, SyntaxTheme, SyntaxThemeDefinition, SyntaxThemePreset, SyntaxTokenValue,
};

#[test]
fn theme_publishes_mode_pairs_and_resets_nested_diff_defaults() {
    let mut theme = SyntaxThemePreset::Dracula.definition();
    theme.colors[0] = SyntaxTokenValue::LightDark {
        light: SyntaxColor::new("rgb(1 2 3 / 50%)").unwrap(),
        dark: SyntaxColor::new("#fff").unwrap(),
    };
    let html = render_element(rsx! {
        SyntaxTheme { theme,
            SyntaxTheme { theme: SyntaxThemePreset::GitHubLight.definition(), "Code" }
        }
    });
    assert!(
        html.contains("data-astryx-syntax-theme=\"dracula\""),
        "{html}"
    );
    assert!(
        html.contains("--color-syntax-keyword:light-dark(rgb(1 2 3 / 50%), #fff);"),
        "{html}"
    );
    assert!(
        html.contains("--color-syntax-background:#ffffff;"),
        "{html}"
    );
    assert_eq!(
        html.matches("--color-syntax-added-marker:var(--color-syntax-punctuation);")
            .count(),
        2
    );
}

#[test]
fn documented_presets_have_pinned_names_and_colors() {
    for (preset, name, keyword, background) in [
        (
            SyntaxThemePreset::OneDarkPro,
            "one-dark-pro",
            "#c678dd",
            "#282c34",
        ),
        (SyntaxThemePreset::Dracula, "dracula", "#ff79c6", "#282a36"),
        (SyntaxThemePreset::Monokai, "monokai", "#f92672", "#272822"),
        (SyntaxThemePreset::Nord, "nord", "#81a1c1", "#2e3440"),
        (
            SyntaxThemePreset::TokyoNight,
            "tokyo-night",
            "#9d7cd8",
            "#1a1b26",
        ),
        (
            SyntaxThemePreset::CatppuccinMocha,
            "catppuccin-mocha",
            "#cba6f7",
            "#1e1e2e",
        ),
        (
            SyntaxThemePreset::GitHubLight,
            "github-light",
            "#cf222e",
            "#ffffff",
        ),
        (
            SyntaxThemePreset::GitHubDark,
            "github-dark",
            "#ff7b72",
            "#0d1117",
        ),
        (
            SyntaxThemePreset::SolarizedLight,
            "solarized-light",
            "#859900",
            "#fdf6e3",
        ),
        (
            SyntaxThemePreset::OneLight,
            "one-light",
            "#a626a4",
            "#fafafa",
        ),
    ] {
        let theme = preset.definition();
        assert_eq!(theme.name, name);
        assert_eq!(
            theme.token("keyword").unwrap().to_string(),
            keyword,
            "{name}"
        );
        assert_eq!(
            theme.token("background").unwrap().to_string(),
            background,
            "{name}"
        );
    }
}

#[test]
fn custom_theme_exposes_all_fourteen_roles_as_color_data() {
    let roles = [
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
    let theme = SyntaxThemeDefinition::new(
        "custom",
        std::array::from_fn(|i| {
            let light = SyntaxColor::new(format!("#0000{i:02x}")).unwrap();
            if i % 2 == 0 {
                SyntaxTokenValue::Color(light)
            } else {
                SyntaxTokenValue::LightDark {
                    light,
                    dark: SyntaxColor::new("oklch(0.75 0.12 180)").unwrap(),
                }
            }
        }),
    );
    let html = render_element(rsx! { SyntaxTheme { theme: theme.clone(), "Content" } });
    for (i, role) in roles.into_iter().enumerate() {
        let expected = if i % 2 == 0 {
            format!("#0000{i:02x}")
        } else {
            format!("light-dark(#0000{i:02x}, oklch(0.75 0.12 180))")
        };
        assert_eq!(theme.token(role).unwrap().to_string(), expected);
        assert!(
            html.contains(&format!("--color-syntax-{role}:{expected};")),
            "{html}"
        );
    }
    assert!(theme.token("unknown").is_none());
}

#[component]
fn KeywordProbe() -> Element {
    let color = SyntaxThemeDefinition::use_current()
        .and_then(|theme| theme.token("keyword").map(ToString::to_string));
    rsx! { span { "data-keyword-color": color.as_deref().unwrap_or("none") } }
}

#[test]
fn hook_reads_the_nearest_region_and_does_not_leak_to_siblings() {
    let html = render_element(rsx! {
        KeywordProbe {}
        SyntaxTheme { theme: SyntaxThemePreset::OneDarkPro.definition(),
            KeywordProbe {}
            SyntaxTheme { theme: SyntaxThemePreset::GitHubLight.definition(), KeywordProbe {} }
            KeywordProbe {}
        }
        KeywordProbe {}
    });
    let colors: Vec<_> = html
        .match_indices("data-keyword-color=\"")
        .map(|(index, attr)| html[index + attr.len()..].split('"').next().unwrap())
        .collect();
    assert_eq!(colors, ["none", "#c678dd", "#cf222e", "#c678dd", "none"]);
}

#[test]
fn token_rejects_values_that_escape_the_declaration() {
    for value in [
        "",
        "red; color: blue",
        "red, blue",
        "red)",
        "rgb(0 0 0",
        "red/*",
        "red!",
    ] {
        assert!(SyntaxColor::new(value).is_err(), "{value}");
    }
}
