use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Theme, ThemeMode, ThemeName};

#[path = "../examples/showcase/theme.rs"]
mod theme_showcase;

use theme_showcase::ThemeExamples;

#[test]
fn showcase_switcher_starts_with_warm_object_and_hooks_render_concrete_values() {
    let mut dom = VirtualDom::new(ThemeExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let switcher = html
        .split("id=\"theme-switcher\"")
        .nth(1)
        .unwrap()
        .split("id=\"theme-ocean\"")
        .next()
        .unwrap();
    assert!(switcher.contains("Theme — Switch Themes"), "{switcher}");
    for value in ["Warm", "Forest"] {
        assert!(
            switcher.contains(&format!("value=\"{value}\"")),
            "{switcher}"
        );
    }
    assert!(
        switcher.contains("data-astryx-theme=\"warm-docs\""),
        "{switcher}"
    );
    assert!(
        !switcher.contains("data-astryx-theme=\"forest-docs\""),
        "{switcher}"
    );
    assert!(switcher.contains("--radius-container:20px;"), "{switcher}");
    assert!(switcher.contains("Warm preview"), "{switcher}");
    assert!(switcher.contains("Save changes"), "{switcher}");

    let chart = html
        .split("id=\"theme-token-values\"")
        .nth(1)
        .unwrap()
        .split("id=\"theme-active-name\"")
        .next()
        .unwrap();
    assert!(chart.contains("useTheme — Token Values"), "{chart}");
    assert!(chart.contains("ocean · light"), "{chart}");
    assert_eq!(chart.matches("fill=\"#0171E3\"").count(), 2, "{chart}");
    assert!(chart.contains("fill=\"#8494A3\""), "{chart}");
    assert!(chart.contains("fill=\"#0A1317\""), "{chart}");
    assert!(chart.contains("aria-label=\"Themed bar chart\""), "{chart}");
    assert!(!chart.contains("fill=\"var("), "{chart}");
    let active_name = html
        .split("id=\"theme-active-name\"")
        .nth(1)
        .unwrap()
        .split("id=\"theme-name-identity\"")
        .next()
        .unwrap();
    assert!(
        active_name.contains("useThemeName — Active theme"),
        "{active_name}"
    );
    assert!(
        active_name.contains("data-astryx-theme=\"harbor\""),
        "{active_name}"
    );
    assert!(
        active_name.contains("id=\"theme-name-value\""),
        "{active_name}"
    );
    assert!(active_name.contains(">harbor</"), "{active_name}");
    assert!(!active_name.contains("No theme"), "{active_name}");
}

#[test]
fn ocean_usage_emits_exact_pairs_and_one_fixed_radius_under_an_application_owned_name() {
    for name in ["ocean", "application-owned-palette"] {
        let theme = ThemeName::define_theme(
            name,
            [
                ("--color-accent", ["#0077B6", "#48CAE4"].into()),
                ("--color-background-surface", ["#F0F8FF", "#0A1628"].into()),
                ("--color-text-primary", ["#0A1317", "#FFFFFF"].into()),
                ("--radius-container", "16px".into()),
            ],
        )
        .unwrap();
        assert_eq!(
            theme.token_css(),
            format!(
                "[data-astryx-theme=\"{name}\"] {{--color-accent:light-dark(#0077B6, #48CAE4);--color-background-surface:light-dark(#F0F8FF, #0A1628);--color-text-primary:light-dark(#0A1317, #FFFFFF);--radius-container:16px;}}\n"
            )
        );
    }
    assert!(ThemeName::new("ocean").unwrap().token_css().is_empty());
}

#[test]
fn showcase_renders_apply_nested_and_distinct_with_shared_child_content() {
    let mut dom = VirtualDom::new(ThemeExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for heading in [
        "Theme — Apply Theme",
        "Theme — Nested Theme",
        "Theme — Distinct Themes",
    ] {
        assert!(html.contains(heading), "{html}");
    }
    let distinct = html
        .split("id=\"theme-distinct\"")
        .nth(1)
        .unwrap()
        .split("id=\"theme-switcher\"")
        .next()
        .unwrap();
    assert_eq!(distinct.matches("data-astryx-theme=").count(), 2);
    for content in [
        "title=\"Active\"",
        "The same content inherits the provider’s colors and radius.",
    ] {
        assert_eq!(distinct.matches(content).count(), 2, "{distinct}");
    }
}

#[test]
fn all_motion_characters_accept_continuous_tempo_and_preserve_exit_easing() {
    for (character, easing) in [
        ("crisp", "cubic-bezier(0, 0, 0.2, 1)"),
        ("standard", "var(--ease-standard)"),
        ("expressive", "cubic-bezier(0.3, 1.2, 0.5, 1)"),
    ] {
        for (tempo, medium_ms) in [
            (0.75, 308),
            (0.89, 365),
            (1.0, 410),
            (1.123, 460),
            (1.17, 480),
            (1.5, 615),
        ] {
            let css = ThemeName::CORE
                .with_motion(character.parse().unwrap(), tempo)
                .token_css();
            assert!(
                css.contains(&format!("--duration-medium:{medium_ms}ms;")),
                "{css}"
            );
            assert!(
                css.contains(&format!("--_astryx-motion-tempo:{tempo};")),
                "{css}"
            );
            assert!(css.contains(&format!("--ease-entrance:{easing};")), "{css}");
            assert!(css.contains(&format!("--ease-move:{easing};")), "{css}");
            assert!(!css.contains("--ease-exit:"), "{css}");
        }
    }
    for (tempo, clamped) in [(0.1, 0.75), (2.0, 1.5)] {
        assert_eq!(
            ThemeName::CORE
                .with_motion("standard".parse().unwrap(), tempo)
                .token_css(),
            ThemeName::CORE
                .with_motion("standard".parse().unwrap(), clamped)
                .token_css()
        );
    }
}

#[test]
fn every_documented_token_family_accepts_custom_values_and_static_css_matches_runtime() {
    let theme = ThemeName::define_theme(
        "bespoke",
        [
            ("--color-accent", ["#125678", "#abcdef"].into()),
            ("--color-background-surface", ["#eefafe", "#071523"].into()),
            ("--color-background-body", ["#fafafa", "#101010"].into()),
            ("--color-text-primary", ["#172839", "#e1e2e3"].into()),
            ("--color-text-secondary", ["#345678", "#b1c2d3"].into()),
            ("--radius-container", "13px".into()),
            ("--spacing-4", "1.37rem".into()),
            ("--application-owned-token", "calc(2px + 1rem)".into()),
        ],
    )
    .unwrap();
    let css = theme.token_css();
    for declaration in [
        "--color-accent:light-dark(#125678, #abcdef);",
        "--color-background-surface:light-dark(#eefafe, #071523);",
        "--color-background-body:light-dark(#fafafa, #101010);",
        "--color-text-primary:light-dark(#172839, #e1e2e3);",
        "--color-text-secondary:light-dark(#345678, #b1c2d3);",
        "--radius-container:13px;",
        "--spacing-4:1.37rem;",
        "--application-owned-token:calc(2px + 1rem);",
    ] {
        assert!(css.contains(declaration), "{css}");
    }
    let declarations = css
        .strip_prefix("[data-astryx-theme=\"bespoke\"] {")
        .unwrap()
        .strip_suffix("}\n")
        .unwrap();
    let mut dom = VirtualDom::new_with_props(IdenticalChildren, IdenticalChildrenProps { theme });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains(&format!("style=\"{declarations}\"")),
        "{html}"
    );
    assert!(html.contains("data-astryx-theme=\"bespoke\">"), "{html}");
    assert_eq!(
        html.matches("--application-owned-token:").count(),
        1,
        "{html}"
    );
    assert_eq!(html.matches("Identical child").count(), 2, "{html}");
}

#[component]
fn IdenticalChildren(theme: ThemeName) -> Element {
    rsx! {
        Theme { theme, span { "Identical child" } }
        Theme { theme: ThemeName::new("bespoke")?, span { "Identical child" } }
    }
}

#[test]
fn system_is_default_and_only_forced_modes_emit_scheme_attributes() {
    assert!(ThemeMode::default() == ThemeMode::System);
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Theme { theme: ThemeName::CORE, span { "System content" } }
            Theme { theme: ThemeName::CORE, mode: ThemeMode::Light,
                Theme { theme: ThemeName::CORE, span { "Reset inside light" } }
            }
            Theme { theme: ThemeName::CORE, mode: ThemeMode::Dark,
                Theme { theme: ThemeName::CORE, span { "Reset inside dark" } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-theme=\"light\"").count(), 1, "{html}");
    assert_eq!(html.matches("data-theme=\"dark\"").count(), 1, "{html}");
    assert_eq!(html.matches("data-theme=").count(), 2, "{html}");
    assert_eq!(html.matches("color-scheme:light dark").count(), 2, "{html}");
    assert!(html.contains("style=\"color-scheme:light\""), "{html}");
    assert!(html.contains("style=\"color-scheme:dark\""), "{html}");
}
