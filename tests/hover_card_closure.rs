use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    HoverCardIndication, HoverCardOptions, HoverCardWithOptions, LayerPlacement, PopoverAlignment,
};

#[test]
fn scalar_and_mixed_triggers_ignore_holes_and_keep_rich_unnamed_content() {
    let mut dom = VirtualDom::new(|| {
        let count = 42;
        let missing: Option<Element> = None;
        rsx! {
            HoverCardWithOptions { content: rsx! { strong { "Text preview" } }, "Text" }
            HoverCardWithOptions { content: rsx! { strong { "Number preview" } }, "{count}" }
            HoverCardWithOptions {
                content: rsx! { strong { "Mixed preview" } p { "Supplementary context" } },
                "Edited {count}"
                if false { "absent" }
                {missing}
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let anchors: Vec<_> = html
        .split("<span ")
        .filter_map(|span| span.split('>').next())
        .filter(|attrs| attrs.contains("astryx-hover-card__anchor"))
        .collect();
    assert_eq!(anchors.len(), 3, "{html}");
    for anchor in anchors {
        assert!(anchor.contains("data-hover-text=\"true\""), "{anchor}");
        assert!(
            anchor
                .split_ascii_whitespace()
                .any(|attr| matches!(attr, "tabindex=0" | "tabindex=\"0\"")),
            "{anchor}"
        );
    }
    assert_eq!(html.matches("role=\"group\"").count(), 3, "{html}");
    assert!(!html.contains("aria-label="), "{html}");
    for content in [
        "<strong>Text preview</strong>",
        "<strong>Number preview</strong>",
        "<strong>Mixed preview</strong><p>Supplementary context</p>",
        "Edited 42",
    ] {
        assert!(html.contains(content), "{html}");
    }
    assert!(!html.contains("absent"), "{html}");
}

#[test]
fn renders_every_placement_alignment_pair() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for placement in [LayerPlacement::Above, LayerPlacement::Below, LayerPlacement::Start, LayerPlacement::End] {
                for alignment in [PopoverAlignment::Start, PopoverAlignment::Center, PopoverAlignment::End] {
                    HoverCardWithOptions {
                        options: HoverCardOptions { placement, alignment, ..Default::default() },
                        content: rsx! { "Preview" },
                        "Trigger"
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let surfaces: Vec<_> = html
        .split("<div ")
        .filter_map(|div| div.split('>').next())
        .filter(|attrs| attrs.contains("astryx-popover astryx-hover-card"))
        .collect();
    assert_eq!(surfaces.len(), 12, "{html}");
    for (surface, (placement, alignment)) in surfaces.iter().zip(
        ["above", "below", "start", "end"]
            .into_iter()
            .flat_map(|placement| {
                ["start", "center", "end"]
                    .into_iter()
                    .map(move |alignment| (placement, alignment))
            }),
    ) {
        assert!(
            surface.contains(&format!("data-placement=\"{placement}\"")),
            "{surface}"
        );
        assert!(
            surface.contains(&format!("data-alignment=\"{alignment}\"")),
            "{surface}"
        );
    }
}

#[test]
fn indication_auto_yes_no_only_marks_text_triggers() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for indication in [HoverCardIndication::Auto, HoverCardIndication::Yes, HoverCardIndication::No] {
                HoverCardWithOptions {
                    has_hover_indication: indication,
                    content: rsx! { "Text preview" },
                    "Text trigger"
                }
                HoverCardWithOptions {
                    has_hover_indication: indication,
                    content: rsx! { "Element preview" },
                    button { "Element trigger" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let anchors: Vec<_> = html
        .split("<span ")
        .filter_map(|span| span.split('>').next())
        .filter(|attrs| attrs.contains("astryx-hover-card__anchor"))
        .collect();
    assert_eq!(anchors.len(), 6, "{html}");
    for (anchor, is_indicated) in anchors.iter().zip([true, false, true, false, false, false]) {
        assert_eq!(
            anchor.contains("data-hover-indication=\"true\""),
            is_indicated,
            "{anchor}"
        );
    }
}
