use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Collapsible, CollapsibleChevronPosition};

#[test]
fn standalone_value_without_a_group_keeps_the_default_open_and_enabled() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Collapsible { trigger: rsx! { "Details" }, value: "details", "Visible content" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(html.contains("data-chevron-position=\"end\""), "{html}");
    assert!(html.contains("Visible content"), "{html}");
    for unexpected in ["aria-disabled", "tabindex", " hidden"] {
        assert!(!html.contains(unexpected), "{html}");
    }
}

#[test]
fn disabled_default_open_keeps_trigger_and_children_visible() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Collapsible { trigger: rsx! { "Unavailable details" }, is_disabled: true,
                input { value: "Still available" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "<button",
        "Unavailable details",
        "aria-expanded=\"true\"",
        "aria-disabled=\"true\"",
        "Still available",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains(" hidden"), "{html}");
    assert!(!html.contains(" disabled"), "{html}");
}

#[test]
fn controlled_state_beats_conflicting_default_and_positions_order_the_chevron() {
    for is_open in [false, true] {
        for position in [
            CollapsibleChevronPosition::Start,
            CollapsibleChevronPosition::End,
        ] {
            let mut dom =
                VirtualDom::new_with_props(controlled_position_fixture, (is_open, position));
            dom.rebuild_in_place();
            let html = render(&dom);
            assert!(
                html.contains(&format!("aria-expanded=\"{is_open}\"")),
                "{html}"
            );
            assert_eq!(html.contains(" hidden"), !is_open, "{html}");
            let chevron = html.find("class=\"astryx-collapsible-chevron\"").unwrap();
            let label = html
                .find("class=\"astryx-collapsible-trigger__label\"")
                .unwrap();
            let is_start = position == CollapsibleChevronPosition::Start;
            assert_eq!(chevron < label, is_start, "{html}");
            let expected_path = if is_start {
                "M9 18l6-6-6-6"
            } else {
                "M6 9l6 6 6-6"
            };
            assert!(html.contains(expected_path), "{html}");
            assert!(html.contains("aria-hidden=\"true\""), "{html}");
            assert!(html.contains("Retained child"), "{html}");
            assert_eq!(html.matches("<button").count(), 1, "{html}");
        }
    }
}

fn controlled_position_fixture((is_open, position): (bool, CollapsibleChevronPosition)) -> Element {
    rsx! {
        Collapsible {
            trigger: rsx! { "Controlled details" },
            is_open,
            default_is_open: !is_open,
            chevron_position: position,
            "Retained child"
        }
    }
}

#[test]
fn renders_closed_content_without_unmounting_it() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Collapsible { trigger: rsx! { "Details" }, is_open: false, is_disabled: true,
                input { value: "Retained" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let panel_id = html
        .split("aria-controls=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("controls ID");
    assert!(html.contains(&format!("id=\"{panel_id}\"")), "{html}");
    let trigger = html
        .split_once("<button ")
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(attributes, _)| attributes)
        .expect("trigger opening tag");
    // Dioxus SSR can serialize numeric attributes without quotes.
    assert!(
        trigger
            .split_ascii_whitespace()
            .any(|attr| matches!(attr, "tabindex=-1" | "tabindex=\"-1\"")),
        "expected the disabled trigger to be out of the tab order: {trigger}"
    );
    for attribute in [
        "aria-expanded=\"false\"",
        "aria-disabled=\"true\"",
        " hidden",
        "Retained",
    ] {
        assert!(html.contains(attribute), "{html}");
    }
}
