use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ItemAlign, ItemLabel, List, ListDensity, ListItem, ListMarkerStyle};

#[test]
fn inherits_list_settings_and_keeps_actions_caller_owned() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            List { density: ListDensity::Compact, list_style: ListMarkerStyle::Decimal, has_dividers: true,
                ListItem { label: "Install", id: "install", end_content: rsx! { button { "Details" } } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, row) = html.split_once("<li ").unwrap();
    for expected in [
        "id=\"install\"",
        "data-density=\"compact\"",
        "data-kind=\"decimal\"",
        "aria-hidden=\"true\"",
        "astryx-list-item--divided",
        "Details",
    ] {
        assert!(row.contains(expected), "missing {expected}: {html}");
    }
    assert!(!row.contains("tabindex"));
    assert!(row.contains("data-align=\"center\""));
    assert!(!row.contains("aria-selected"));
    assert!(!row.contains("aria-current"));
    assert!(!row.contains("aria-disabled"));
}

#[test]
fn forwards_alignment_and_keeps_rich_content_unclamped() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            List {
                ListItem { label: "Plain label", description: Some("Plain description".into()), align: ItemAlign::Start }
                ListItem { label: ItemLabel::Rich(rsx! { strong { "Rich label" } }), align: ItemAlign::FirstLine,
                    description: Some(ItemLabel::Rich(rsx! { em { "Rich description" } })),
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let mut rows = html.split("<li ").skip(1);
    let plain = rows.next().unwrap();
    let rich = rows.next().unwrap();

    assert!(plain.contains("data-align=\"start\""));
    assert_eq!(plain.matches("data-clamp=\"single\"").count(), 2);
    assert!(rich.contains("data-align=\"first-line\""));
    assert!(rich.contains("<strong>Rich label</strong>"));
    assert!(rich.contains("<em>Rich description</em>"));
    assert!(!rich.contains("data-clamp"));
}
