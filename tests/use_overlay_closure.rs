use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Overlay, OverlayScrimMode, OverlayShowOn};

// Overlay delegates to the private Overlay-owned use_overlay hook. Exercise that
// path without exporting a new public API just for these contract assertions.
#[test]
fn every_trigger_policy_respects_both_controlled_overrides() {
    for (show_on, automatic_reveal) in [
        (OverlayShowOn::Always, "open"),
        (OverlayShowOn::Hover, "hover"),
        (OverlayShowOn::Focus, "focus"),
        (OverlayShowOn::HoverOrFocus, "hover"),
    ] {
        for (is_open, expected_reveal) in [
            (None, automatic_reveal),
            (Some(true), "open"),
            (Some(false), "closed"),
        ] {
            let html = render_element(rsx! {
                Overlay { show_on, is_open, content: rsx! { button { "Details" } } }
            });
            assert!(
                html.contains(&format!("data-reveal=\"{expected_reveal}\"")),
                "{html}"
            );
            assert_eq!(html.contains(" inert"), is_open == Some(false), "{html}");
            assert!(!html.contains("data-touch-open"), "{html}");
        }
    }
}

#[test]
fn scrim_modes_select_background_and_only_colored_scrims_override_media_theme() {
    for (scrim, paint, media) in [
        (OverlayScrimMode::Dark, "dark", Some("dark")),
        (OverlayScrimMode::Light, "light", Some("light")),
        (OverlayScrimMode::None, "none", None),
    ] {
        let html = render_element(rsx! {
            Overlay { scrim, content: rsx! { span { "Details" } } }
        });
        assert!(html.contains(&format!("data-scrim=\"{paint}\"")), "{html}");
        match media {
            Some(media) => assert!(
                html.contains(&format!("data-astryx-media=\"{media}\"")),
                "{html}"
            ),
            None => assert!(!html.contains("data-astryx-media"), "{html}"),
        }
        assert!(html.contains("data-reveal=\"open\""), "{html}");
    }
}

#[test]
fn omitted_options_select_always_and_dark() {
    let html = render_element(rsx! { Overlay { content: rsx! { "Details" } } });
    assert!(html.contains("data-reveal=\"open\""), "{html}");
    assert!(html.contains("data-scrim=\"dark\""), "{html}");
    assert!(html.contains("data-astryx-media=\"dark\""), "{html}");
    assert!(!html.contains(" inert"), "{html}");
}
