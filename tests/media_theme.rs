use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{MediaTheme, MediaThemeFallback, MediaThemeMode};

#[test]
fn auto_uses_dark_by_default_and_accepts_light_on_the_server() {
    let default = render_element(rsx! { MediaTheme { mode: MediaThemeMode::Auto, "Media" } });
    assert!(default.contains("data-astryx-media=\"dark\""), "{default}");

    let light = render_element(
        rsx! { MediaTheme { mode: MediaThemeMode::Auto, fallback: MediaThemeFallback::Light, "Media" } },
    );
    assert!(light.contains("data-astryx-media=\"light\""), "{light}");
}

#[test]
fn explicit_modes_ignore_fallback_and_keep_the_wrapper() {
    for (mode, fallback, expected) in [
        (
            MediaThemeMode::Dark,
            MediaThemeFallback::Light,
            Some("dark"),
        ),
        (
            MediaThemeMode::Light,
            MediaThemeFallback::Dark,
            Some("light"),
        ),
        (MediaThemeMode::Off, MediaThemeFallback::Light, None),
    ] {
        let html = render_element(rsx! { MediaTheme { mode, fallback, span { "Media" } } });
        assert!(html.starts_with("<div"), "{html}");
        assert!(html.ends_with("<span>Media</span></div>"), "{html}");
        if let Some(expected) = expected {
            assert!(
                html.contains(&format!("data-astryx-media=\"{expected}\"")),
                "{html}"
            );
        } else {
            assert!(!html.contains("data-astryx-media="), "{html}");
        }
    }
}
