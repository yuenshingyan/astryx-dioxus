use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Card, Overlay, OverlayAlign, OverlayPosition, OverlayScrimMode, OverlayShowOn,
};

#[test]
fn defaults_mount_base_and_dark_scrim_in_order() {
    let html = render_element(
        rsx! { Overlay { content: rsx! { span { "Details" } }, img { alt: "Landscape" } } },
    );
    assert!(
        html.contains("data-position=\"fill\"") && html.contains("data-align=\"end\""),
        "{html}"
    );
    assert!(
        html.contains("data-astryx-media=\"dark\"") && html.contains("data-reveal=\"open\""),
        "{html}"
    );
    assert!(html.find("Landscape").unwrap() < html.find("Details").unwrap());
}

#[test]
fn controlled_state_overrides_every_reveal_policy() {
    for show_on in [
        OverlayShowOn::Always,
        OverlayShowOn::Hover,
        OverlayShowOn::Focus,
        OverlayShowOn::HoverOrFocus,
    ] {
        for is_open in [false, true] {
            let html = render_element(rsx! {
                Overlay { show_on, is_open, content: rsx! { button { "Quick view" } } }
            });
            let reveal = if is_open { "open" } else { "closed" };
            assert!(
                html.contains(&format!("data-reveal=\"{reveal}\"")),
                "{html}"
            );
            assert_eq!(html.contains(" inert"), !is_open, "{html}");
            assert!(!html.contains("data-touch-open"), "{html}");
        }
    }
}

#[test]
fn all_scrim_position_and_alignment_combinations_preserve_content() {
    for (scrim, paint, media) in [
        (OverlayScrimMode::Dark, "dark", Some("dark")),
        (OverlayScrimMode::Light, "light", Some("light")),
        (OverlayScrimMode::None, "none", None),
    ] {
        for (position, placement) in [
            (OverlayPosition::Fill, "fill"),
            (OverlayPosition::Bottom, "bottom"),
            (OverlayPosition::Top, "top"),
        ] {
            for (align, alignment) in [
                (OverlayAlign::Start, "start"),
                (OverlayAlign::Center, "center"),
                (OverlayAlign::End, "end"),
            ] {
                let html = render_element(rsx! {
                    Overlay { scrim, position, align, content: rsx! { span { "Compact label" } } }
                });
                for expected in [
                    format!("data-scrim=\"{paint}\""),
                    format!("data-position=\"{placement}\""),
                    format!("data-align=\"{alignment}\""),
                ] {
                    assert!(html.contains(&expected), "missing {expected}: {html}");
                }
                assert!(html.contains("Compact label"), "{html}");
                if let Some(media) = media {
                    assert!(
                        html.contains(&format!("data-astryx-media=\"{media}\"")),
                        "{html}"
                    );
                } else {
                    assert!(!html.contains("data-astryx-media"), "{html}");
                }
            }
        }
    }
}

#[test]
fn card_base_and_required_action_share_the_host_not_a_popover() {
    let html = render_element(rsx! {
        Overlay { id: "bounded-card", "aria-label": "Card preview",
            content: rsx! { button { "Quick view" } },
            Card { "Base card" }
        }
    });
    let root = html.split_once('>').unwrap().0;
    assert!(root.contains("id=\"bounded-card\""), "{html}");
    assert!(root.contains("aria-label=\"Card preview\""), "{html}");
    assert!(html.find("Base card").unwrap() < html.find("astryx-overlay-scrim").unwrap());
    assert!(html.find("astryx-overlay-scrim").unwrap() < html.find("Quick view").unwrap());
    assert!(!html.contains("popover="), "{html}");
    assert!(!html.contains("role=\"dialog\""), "{html}");
}

#[test]
fn explicit_close_wins_over_reveal_and_disables_interaction() {
    let html = render_element(
        rsx! { Overlay { scrim: OverlayScrimMode::None, position: OverlayPosition::Top, align: OverlayAlign::Start,
            show_on: OverlayShowOn::Always, is_open: false, content: rsx! { button { "Details" } }, id: "media",
        } },
    );
    for expected in [
        "id=\"media\"",
        "data-reveal=\"closed\"",
        "data-position=\"top\"",
        "data-align=\"start\"",
        " inert",
        "<button>Details</button>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("data-astryx-media"));
}

#[test]
fn automatic_reveal_distinguishes_focus_and_the_hover_aliases() {
    for (show_on, reveal) in [
        (OverlayShowOn::Focus, "focus"),
        (OverlayShowOn::Hover, "hover"),
        (OverlayShowOn::HoverOrFocus, "hover"),
    ] {
        let html =
            render_element(rsx! { Overlay { show_on, content: rsx! { button { "Details" } } } });
        assert!(
            html.contains(&format!("data-reveal=\"{reveal}\"")),
            "{html}"
        );
        assert!(!html.contains(" inert"), "{html}");
    }
}

#[test]
fn explicit_open_and_light_bottom_strip_render_with_native_root_attributes() {
    let html = render_element(rsx! {
        Overlay { id: "preview", class: "custom-frame", "aria-label": "Media preview", "data-product": "mug",
            show_on: OverlayShowOn::Focus, is_open: true, scrim: OverlayScrimMode::Light,
            align: OverlayAlign::Center, position: OverlayPosition::Bottom, content: rsx! { span { "Details" } },
            video {}
        }
    });
    let root = html.split_once('>').unwrap().0;
    for expected in [
        "<div",
        "id=\"preview\"",
        "class=\"astryx-overlay custom-frame\"",
        "aria-label=\"Media preview\"",
        "data-product=\"mug\"",
    ] {
        assert!(root.contains(expected), "missing {expected}: {html}");
    }
    for expected in [
        "data-reveal=\"open\"",
        "data-astryx-media=\"light\"",
        "data-position=\"bottom\"",
        "data-align=\"center\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains(" inert"), "{html}");
    assert!(html.find("<video").unwrap() < html.find("Details").unwrap());
}
