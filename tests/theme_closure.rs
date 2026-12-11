use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Theme, ThemeMode, ThemeName};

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
