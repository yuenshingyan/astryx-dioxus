use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ImageMode, MediaTheme, MediaThemeMode, UseImageModeOptions, use_image_mode};

#[derive(Clone, PartialEq, Props)]
struct OverlayProps {
    src: Option<String>,
    fallback: Option<ImageMode>,
}

fn overlay(props: OverlayProps) -> Element {
    let detected = use_image_mode(
        props.src.as_deref(),
        UseImageModeOptions {
            fallback: props.fallback,
            ..UseImageModeOptions::default()
        },
    );
    let mode = match detected {
        Some(ImageMode::Dark) => MediaThemeMode::Dark,
        Some(ImageMode::Light) => MediaThemeMode::Light,
        None => MediaThemeMode::Off,
    };
    rsx! { MediaTheme { mode, span { "Photo caption" } } }
}

#[test]
fn unresolved_image_fallback_pairs_with_explicit_media_theme() {
    // SSR has no browser result: this verifies the caller's pairing, not fetch failures.
    for src in [None, Some("/first.png"), Some("/replacement.png")] {
        for fallback in [None, Some(ImageMode::Dark), Some(ImageMode::Light)] {
            let mut dom = VirtualDom::new_with_props(
                overlay,
                OverlayProps {
                    src: src.map(str::to_owned),
                    fallback,
                },
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            assert!(html.contains("<span>Photo caption</span>"), "{html}");
            match fallback {
                Some(ImageMode::Dark) => {
                    assert!(html.contains("data-astryx-media=\"dark\""), "{html}");
                }
                Some(ImageMode::Light) => {
                    assert!(html.contains("data-astryx-media=\"light\""), "{html}");
                }
                None => assert!(!html.contains("data-astryx-media="), "{html}"),
            }
        }
    }
}
