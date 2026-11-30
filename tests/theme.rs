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
