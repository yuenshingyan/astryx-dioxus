use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    SyntaxColor, SyntaxTheme, SyntaxThemeDefinition, SyntaxThemePreset, SyntaxTokenValue,
};

#[test]
fn validation_count_does_not_infer_an_eleventh_documented_preset() {
    let notes = include_str!("../docs/syntax-theme-port.md");
    assert!(
        notes.contains("tokens were validated against 11 community themes but lists ten presets")
    );
    assert!(notes.contains("does not infer an eleventh preset"));

    let presets = [
        SyntaxThemePreset::OneDarkPro,
        SyntaxThemePreset::Dracula,
        SyntaxThemePreset::Monokai,
        SyntaxThemePreset::Nord,
        SyntaxThemePreset::TokyoNight,
        SyntaxThemePreset::CatppuccinMocha,
        SyntaxThemePreset::GitHubLight,
        SyntaxThemePreset::GitHubDark,
        SyntaxThemePreset::SolarizedLight,
        SyntaxThemePreset::OneLight,
    ];
    // No wildcard: an added preset must explicitly reconsider this documentation contract.
    let documented_names = presets.map(|preset| match preset {
        SyntaxThemePreset::OneDarkPro => "oneDarkPro",
        SyntaxThemePreset::Dracula => "dracula",
        SyntaxThemePreset::Monokai => "monokai",
        SyntaxThemePreset::Nord => "nord",
        SyntaxThemePreset::TokyoNight => "tokyoNight",
        SyntaxThemePreset::CatppuccinMocha => "catppuccinMocha",
        SyntaxThemePreset::GitHubLight => "githubLight",
        SyntaxThemePreset::GitHubDark => "githubDark",
        SyntaxThemePreset::SolarizedLight => "solarizedLight",
        SyntaxThemePreset::OneLight => "oneLight",
    });
    // Exact list from the pinned English usage description, not its validation count.
    assert_eq!(
        documented_names.join(", "),
        "oneDarkPro, dracula, monokai, nord, tokyoNight, catppuccinMocha, githubLight, githubDark, solarizedLight, oneLight"
    );
    assert_eq!(documented_names.len(), 10);
    for name in documented_names {
        assert!(notes.contains(&format!("(`{name}`)")), "{name}");
    }
}

const ROLES: [&str; 14] = [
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

// Independent expected values from packages/core/src/theme/syntax/presets.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e (the ten documented exports only).
#[test]
fn all_documented_preset_roles_match_the_pinned_upstream_table() {
    for (preset, name, expected) in [
        (
            SyntaxThemePreset::OneDarkPro,
            "one-dark-pro",
            [
                "#c678dd", "#98c379", "#5c6370", "#d19a66", "#61afef", "#e5c07b", "#e06c75",
                "#56b6c2", "#d19a66", "#e06c75", "#d19a66", "#e06c75", "#abb2bf", "#282c34",
            ],
        ),
        (
            SyntaxThemePreset::Dracula,
            "dracula",
            [
                "#ff79c6", "#f1fa8c", "#6272a4", "#bd93f9", "#50fa7b", "#8be9fd", "#f8f8f2",
                "#ff79c6", "#bd93f9", "#ff79c6", "#50fa7b", "#66d9ef", "#f8f8f2", "#282a36",
            ],
        ),
        (
            SyntaxThemePreset::Monokai,
            "monokai",
            [
                "#f92672", "#e6db74", "#75715e", "#ae81ff", "#a6e22e", "#66d9ef", "#f8f8f2",
                "#f92672", "#ae81ff", "#f92672", "#a6e22e", "#66d9ef", "#f8f8f2", "#272822",
            ],
        ),
        (
            SyntaxThemePreset::Nord,
            "nord",
            [
                "#81a1c1", "#a3be8c", "#616e88", "#b48ead", "#88c0d0", "#8fbcbb", "#d8dee9",
                "#81a1c1", "#b48ead", "#81a1c1", "#8fbcbb", "#88c0d0", "#d8dee9", "#2e3440",
            ],
        ),
        (
            SyntaxThemePreset::TokyoNight,
            "tokyo-night",
            [
                "#9d7cd8", "#9ece6a", "#565f89", "#ff9e64", "#7aa2f7", "#2ac3de", "#c0caf5",
                "#89ddff", "#ff9e64", "#f7768e", "#bb9af7", "#73daca", "#9abdf5", "#1a1b26",
            ],
        ),
        (
            SyntaxThemePreset::CatppuccinMocha,
            "catppuccin-mocha",
            [
                "#cba6f7", "#a6e3a1", "#6c7086", "#fab387", "#89b4fa", "#f9e2af", "#cdd6f4",
                "#89dceb", "#fab387", "#f38ba8", "#f9e2af", "#94e2d5", "#bac2de", "#1e1e2e",
            ],
        ),
        (
            SyntaxThemePreset::GitHubLight,
            "github-light",
            [
                "#cf222e", "#0a3069", "#6e7781", "#0550ae", "#8250df", "#953800", "#24292f",
                "#cf222e", "#0550ae", "#116329", "#0550ae", "#0550ae", "#24292f", "#ffffff",
            ],
        ),
        (
            SyntaxThemePreset::GitHubDark,
            "github-dark",
            [
                "#ff7b72", "#a5d6ff", "#8b949e", "#79c0ff", "#d2a8ff", "#ffa657", "#e6edf3",
                "#ff7b72", "#79c0ff", "#7ee787", "#79c0ff", "#79c0ff", "#c9d1d9", "#0d1117",
            ],
        ),
        (
            SyntaxThemePreset::SolarizedLight,
            "solarized-light",
            [
                "#859900", "#2aa198", "#93a1a1", "#d33682", "#268bd2", "#b58900", "#657b83",
                "#859900", "#cb4b16", "#268bd2", "#b58900", "#268bd2", "#586e75", "#fdf6e3",
            ],
        ),
        (
            SyntaxThemePreset::OneLight,
            "one-light",
            [
                "#a626a4", "#50a14f", "#a0a1a7", "#986801", "#4078f2", "#c18401", "#e45649",
                "#0184bc", "#986801", "#e45649", "#986801", "#e45649", "#383a42", "#fafafa",
            ],
        ),
    ] {
        let theme = preset.definition();
        assert_eq!(theme.name, name);
        let html = render_element(rsx! { SyntaxTheme { theme: theme.clone(), "Child" } });
        for (role, value) in ROLES.into_iter().zip(expected) {
            assert_eq!(
                theme.token(role).unwrap().to_string(),
                value,
                "{name}/{role}"
            );
            assert!(
                html.contains(&format!("--color-syntax-{role}:{value};")),
                "{name}/{role}: {html}"
            );
        }
    }
}

#[test]
fn every_role_preserves_fixed_and_paired_custom_data() {
    for is_paired in [false, true] {
        let colors = std::array::from_fn(|index| {
            let light = SyntaxColor::new(format!("var(--caller-color-{index})")).unwrap();
            if is_paired {
                SyntaxTokenValue::LightDark {
                    light,
                    dark: SyntaxColor::new(format!("oklch(0.4 0.1 {})", index * 20)).unwrap(),
                }
            } else {
                SyntaxTokenValue::Color(light)
            }
        });
        let theme = SyntaxThemeDefinition::new("caller-data", colors.clone());
        assert_eq!(theme.colors, colors);
        let html = render_element(rsx! { SyntaxTheme { theme: theme.clone(), "Caller child" } });
        assert!(html.contains("Caller child"), "{html}");
        for (index, role) in ROLES.into_iter().enumerate() {
            assert_eq!(theme.token(role), Some(&colors[index]), "{role}");
            let expected = if is_paired {
                format!(
                    "light-dark(var(--caller-color-{index}), oklch(0.4 0.1 {}))",
                    index * 20
                )
            } else {
                format!("var(--caller-color-{index})")
            };
            assert_eq!(theme.token(role).unwrap().to_string(), expected);
            assert!(
                html.contains(&format!("--color-syntax-{role}:{expected};")),
                "{html}"
            );
        }
    }
}
