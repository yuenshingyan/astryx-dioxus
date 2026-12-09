use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    DrawerHeader, DrawerHeaderEdgeCompensation, InternationalizationProvider, Layout,
    MessagesByLocale,
};

#[test]
fn close_is_optional_and_title_is_a_level_two_heading() {
    let html = render_element(rsx! {
        DrawerHeader { id: "details", title: rsx! { "Details" }, subtitle: rsx! { a { href: "#region", "Region" } },
            start_content: rsx! { span { "Start" } }, end_content: rsx! { span { "Healthy" } },
        }
    });
    let mut remaining = html.as_str();
    for marker in [
        "id=\"details\"",
        "astryx-drawer-header-start-content",
        ">Start</span>",
        "astryx-drawer-header-title-block",
        "<h2 ",
        ">Details</h2>",
        "<span class=\"astryx-text ",
        "data-color=\"secondary\"",
        "<a href=\"#region\">Region</a>",
        "astryx-drawer-header-end-content",
        ">Healthy</span>",
    ] {
        remaining = remaining
            .split_once(marker)
            .unwrap_or_else(|| panic!("missing or out of order: {marker}: {html}"))
            .1;
    }
    for forbidden in [
        "<button",
        "data-compensation",
        "aria-label",
        "tabindex",
        "autofocus",
    ] {
        assert!(!html.contains(forbidden), "unexpected {forbidden}: {html}");
    }
    let empty = render_element(rsx! {
        DrawerHeader { title: rsx! { "Details" }, subtitle: rsx! { "" }, start_content: rsx! {}, end_content: rsx! { "" } }
    });
    for forbidden in [
        "<span class=\"astryx-text ",
        "astryx-drawer-header-start-content",
        "astryx-drawer-header-end-content",
    ] {
        assert!(
            !empty.contains(forbidden),
            "unexpected {forbidden}: {empty}"
        );
    }
}

#[test]
fn close_uses_a_named_native_button_and_matching_tooltip() {
    for (catalog, label, expected) in [
        (None, "", "Close"),
        (Some("Fermer"), "", "Fermer"),
        (Some("Fermer"), " \t", "Fermer"),
        (Some("Fermer"), "Close", "Close"),
        (Some("Fermer"), "Dismiss", "Dismiss"),
        (Some(" \t"), "", "Close"),
    ] {
        let messages: MessagesByLocale = catalog
            .map(|message| {
                (
                    "fr".into(),
                    [("@astryx.dialog.close".into(), message.into())].into(),
                )
            })
            .into_iter()
            .collect();
        let mut dom = VirtualDom::new_with_props(
            |(catalog, label, messages): (Option<&str>, &str, MessagesByLocale)| {
                if catalog.is_some() {
                    rsx! { InternationalizationProvider { locale: "fr-CA", messages,
                        DrawerHeader { title: rsx! { "Details" }, close_label: label, on_open_change: |_| {},
                            end_content: rsx! { button { r#type: "button", "Edit" } },
                        }
                    } }
                } else {
                    rsx! { DrawerHeader { title: rsx! { "Details" }, close_label: label, on_open_change: |_| {},
                        end_content: rsx! { button { r#type: "button", "Edit" } },
                    } }
                }
            },
            (catalog, label, messages),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let (caller_action, trailing) = html
            .split_once(">Edit</button>")
            .expect("independent caller button");
        assert!(caller_action.contains("<button "), "{html}");
        assert!(!caller_action.contains("aria-label"), "{html}");
        let (_, button) = trailing
            .split_once("<button ")
            .expect("native close button after caller action");
        let (attrs, rest) = button.split_once('>').expect("button attributes");
        for expected in [
            format!("aria-label=\"{expected}\""),
            "type=\"button\"".to_owned(),
            "data-variant=\"ghost\"".to_owned(),
            "data-icon-only=\"true\"".to_owned(),
        ] {
            assert!(attrs.contains(&expected), "missing {expected}: {html}");
        }
        assert!(!attrs.contains("aria-describedby"), "{html}");
        let (glyph, tooltip) = rest.split_once("</button>").expect("button end");
        assert!(
            glyph.contains("astryx-drawer-header-close-icon")
                && glyph.contains("aria-hidden=\"true\""),
            "{html}"
        );
        assert!(
            tooltip.contains("role=\"tooltip\"") && tooltip.contains(&format!(">{expected}</div>")),
            "{html}"
        );
    }
}

#[test]
fn divider_overrides_both_layout_defaults_and_inherits_when_omitted() {
    for default_has_dividers in [None, Some(false), Some(true)] {
        for has_divider in [None, Some(false), Some(true)] {
            let mut dom = VirtualDom::new_with_props(
                |(default_has_dividers, has_divider): (Option<bool>, Option<bool>)| {
                    rsx! {
                        Layout { default_has_dividers,
                            header: rsx! { DrawerHeader { title: rsx! { "Details" }, has_divider } },
                        }
                    }
                },
                (default_has_dividers, has_divider),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let (_, band) = html
                .split_once("class=\"astryx-layout-header")
                .expect("LayoutHeader outer band");
            let (attrs, _) = band.split_once('>').expect("LayoutHeader attributes");
            assert_eq!(
                attrs.contains("data-divider=\"true\""),
                has_divider.or(default_has_dividers).unwrap_or(false),
                "{html}"
            );
        }
    }
}

#[test]
fn compensation_does_not_create_an_empty_slot_and_applies_to_close_only_slots() {
    for compensation in [
        None,
        Some(DrawerHeaderEdgeCompensation::Inline),
        Some(DrawerHeaderEdgeCompensation::Block),
        Some(DrawerHeaderEdgeCompensation::All),
    ] {
        for has_close in [false, true] {
            let mut dom = VirtualDom::new_with_props(
                |(compensation, has_close): (Option<DrawerHeaderEdgeCompensation>, bool)| {
                    let close = has_close.then(|| EventHandler::new(|_: bool| {}));
                    rsx! {
                        DrawerHeader { title: rsx! { "Details" },
                            on_open_change: close, end_content_edge_compensation: compensation,
                        }
                    }
                },
                (compensation, has_close),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let slot = html.split_once("class=\"astryx-drawer-header-end-content\"");
            if !has_close {
                assert!(
                    slot.is_none(),
                    "compensation alone must not create a slot: {html}"
                );
                assert!(!html.contains("data-compensation"), "{html}");
                assert!(!html.contains("<button"), "{html}");
                continue;
            }
            let (_, slot) = slot.expect("close-only end slot");
            let (attrs, contents) = slot.split_once('>').expect("end slot attributes");
            let expected = match compensation {
                Some(DrawerHeaderEdgeCompensation::Inline) => "inline",
                Some(DrawerHeaderEdgeCompensation::Block) => "block",
                Some(DrawerHeaderEdgeCompensation::All) | None => "all",
            };
            assert!(
                attrs.contains(&format!("data-compensation=\"{expected}\"")),
                "{html}"
            );
            assert!(contents.contains("aria-label=\"Close\""), "{html}");
            assert_eq!(contents.matches("<button ").count(), 1, "{html}");
        }
    }
}

#[test]
fn end_compensation_overrides_the_close_button_default() {
    for (compensation, expected) in [
        (None, None),
        (Some(DrawerHeaderEdgeCompensation::Inline), Some("inline")),
        (Some(DrawerHeaderEdgeCompensation::Block), Some("block")),
        (Some(DrawerHeaderEdgeCompensation::All), Some("all")),
    ] {
        for has_close in [false, true] {
            let expected = expected.or(has_close.then_some("all"));
            let mut dom = VirtualDom::new_with_props(
                |(compensation, has_close): (Option<DrawerHeaderEdgeCompensation>, bool)| {
                    let close = has_close.then(|| EventHandler::new(|_: bool| {}));
                    rsx! {
                        DrawerHeader { title: rsx! { "Details" }, end_content: rsx! { "0" },
                            on_open_change: close, end_content_edge_compensation: compensation,
                        }
                    }
                },
                (compensation, has_close),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let (_, end_slot) = html
                .split_once("class=\"astryx-drawer-header-end-content\"")
                .expect("end slot");
            let (attrs, rest) = end_slot.split_once('>').expect("end slot attributes");
            assert!(rest.starts_with('0'), "{html}");
            if let Some(expected) = expected {
                assert!(
                    attrs.contains(&format!("data-compensation=\"{expected}\"")),
                    "{html}"
                );
            } else {
                assert!(!attrs.contains("data-compensation"), "{html}");
            }
        }
    }
}
