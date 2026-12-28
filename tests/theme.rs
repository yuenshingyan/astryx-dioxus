use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{SyntaxThemePreset, Theme, ThemeMode, ThemeName};

#[test]
fn system_scope_inside_forced_mode_can_follow_system_again() {
    assert!(ThemeName::new("warm-docs").is_ok());
    assert!(ThemeName::new("warm docs").is_err());
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Theme { theme: ThemeName::NEUTRAL, mode: ThemeMode::Dark,
                Theme { theme: ThemeName::CORE, "Content" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-astryx-theme=\"neutral\""), "{html}");
    assert!(html.contains("data-theme=\"dark\""), "{html}");
    assert!(html.contains("data-astryx-theme=\"core\""), "{html}");
    assert!(html.contains("color-scheme:light dark"), "{html}");
    assert_eq!(html.matches("data-theme=").count(), 1, "{html}");
}

#[test]
fn theme_wide_syntax_is_emitted_on_the_theme_scope_without_a_regional_wrapper() {
    let mut dom = VirtualDom::new(|| {
        let theme = ThemeName::CORE.with_syntax(SyntaxThemePreset::Nord.definition());
        rsx! {
            Theme { theme, mode: ThemeMode::Dark, "Themed child" }
            Theme { theme: ThemeName::CORE, "Unthemed sibling" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("style=\"color-scheme:dark;--color-syntax-keyword:#81a1c1;"),
        "{html}"
    );
    assert_eq!(
        html.matches("--color-syntax-background:#2e3440;").count(),
        1,
        "{html}"
    );
    assert!(!html.contains("data-astryx-syntax-theme"), "{html}");
}

#[test]
fn runtime_and_prebuilt_tokens_share_the_same_declarations() {
    let runtime = ThemeName::define_theme(
        "lagoon",
        [
            ("--color-background-body", ["rgb(0, 2, 5)", "#def"].into()),
            ("--spacing-4", "2rem".into()),
            ("--custom-key", "calc(1px + var(--spacing-4))".into()),
        ],
    )
    .unwrap();
    let declarations = "--color-background-body:light-dark(rgb(0, 2, 5), #def);--custom-key:calc(1px + var(--spacing-4));--spacing-4:2rem;";
    assert_eq!(
        runtime.token_css(),
        format!("[data-astryx-theme=\"lagoon\"] {{{declarations}}}\n")
    );
    let mut dom = VirtualDom::new_with_props(ThemedSiblings, ThemedSiblingsProps { runtime });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains(&format!("style=\"{declarations}\"")),
        "{html}"
    );
    assert_eq!(html.matches("--custom-key").count(), 1, "{html}");
    assert!(!html.contains("data-theme="), "{html}");
    assert!(html.contains("data-astryx-theme=\"lagoon\">"), "{html}");
}

#[test]
fn public_motion_settings_do_not_invent_reduced_motion_ssr_marks() {
    for character in ["crisp", "standard", "expressive"] {
        let theme = ThemeName::CORE.with_motion(character.parse().unwrap(), 1.17);
        let mut dom =
            VirtualDom::new_with_props(ThemedSiblings, ThemedSiblingsProps { runtime: theme });
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(!html.contains("data-astryx-reduced-motion"), "{html}");
        assert!(!html.contains("--_astryx-reduced-motion"), "{html}");
        assert!(!html.contains("<html"), "{html}");
        assert_eq!(html.matches("class=\"astryx-theme\"").count(), 2, "{html}");
    }
}

#[test]
fn theme_motion_accepts_intermediate_tempo_and_explicit_token_overrides() {
    let theme = ThemeName::define_theme("motion", [("--duration-fast", "200ms".into())])
        .unwrap()
        .with_motion("expressive".parse().unwrap(), 1.17);
    let css = theme.token_css();
    assert!(css.contains("--duration-medium:480ms;"), "{css}");
    assert!(
        css.contains("--ease-move:cubic-bezier(0.3, 1.2, 0.5, 1);"),
        "{css}"
    );
    assert!(css.ends_with("--duration-fast:200ms;}\n"), "{css}");
}

#[component]
fn ThemedSiblings(runtime: ThemeName) -> Element {
    rsx! {
        Theme { theme: runtime, "Runtime" }
        Theme { theme: ThemeName::new("lagoon")?, "Static" }
    }
}

#[test]
fn runtime_theme_rejects_invalid_names_and_declaration_breakouts() {
    assert!(ThemeName::define_theme("bad name", []).is_err());
    assert!(ThemeName::define_theme("valid", [("radius-container", "4px".into())]).is_err());
    for invalid in [
        "4px;color:red",
        "var(--other",
        "4px !important",
        "/* 4px",
        "red}span{color:red",
        "red\\",
        "'unclosed",
    ] {
        assert!(
            ThemeName::define_theme("valid", [("--test", invalid.into())]).is_err(),
            "{invalid}"
        );
    }
    assert!(
        ThemeName::define_theme("valid", [("--color", ["red, blue", "green"].into())]).is_err()
    );
}

#[test]
fn providers_supply_nearest_name_and_resolve_declared_tokens_for_forced_schemes() {
    let mut dom = VirtualDom::new(|| {
        let outer = ThemeName::define_theme(
            "out",
            [
                ("--color-accent", ["#123", "#456"].into()),
                ("--radius-container", "10px".into()),
            ],
        )
        .unwrap();
        let inner = ThemeName::define_theme(
            "in",
            [
                ("--color-accent", ["#abc", "#def"].into()),
                ("--radius-container", "16px".into()),
            ],
        )
        .unwrap();
        rsx! {
            Theme { theme: outer, mode: ThemeMode::Light,
                TokenReadout {}
                Theme { theme: inner, mode: ThemeMode::Dark, TokenReadout {} }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("out/out/light/#123/10px"), "{html}");
    assert!(html.contains("in/in/dark/#def/16px"), "{html}");
}

#[component]
fn TokenReadout() -> Element {
    let name = ThemeName::use_theme_name().unwrap();
    let theme = ThemeName::use_theme().unwrap();
    let provider = theme.name();
    let scheme = if theme.mode() == ThemeMode::Dark {
        "dark"
    } else {
        "light"
    };
    let accent = theme.token("--color-accent").unwrap();
    let radius = theme.token("--radius-container").unwrap();
    rsx! { span { "{name}/{provider}/{scheme}/{accent}/{radius}" } }
}
