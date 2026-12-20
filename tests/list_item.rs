use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    ClickableContainerRef, ItemAlign, ItemLabel, List, ListDensity, ListEdge, ListItem,
    ListMarkerStyle,
};

#[path = "../examples/showcase/list_item.rs"]
mod showcase;

fn render_component(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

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
fn native_action_preserves_list_anatomy_and_independent_slot_controls() {
    let html = render_component(|| {
        rsx! {
            List { density: ListDensity::Spacious, edge: ListEdge::Flush,
                list_style: ListMarkerStyle::Circle, has_dividers: true,
                ListItem { id: "action", label: "Action", description: Some("Details".into()),
                    onclick: |_| {}, is_selected: true,
                    start_content: rsx! { input { r#type: "checkbox", "aria-label": "Independent start" } },
                    end_content: rsx! { button { "Independent end" } },
                }
            }
        }
    });
    let row = html.split_once("<li ").unwrap().1;
    for expected in [
        "data-density=\"spacious\"",
        "astryx-list-item--flush",
        "astryx-list-item--divided",
        "data-kind=\"circle\"",
        "aria-hidden=\"true\"",
        "data-selected=\"selected\"",
        "aria-current=\"true\"",
        "type=\"button\"",
        "astryx-item__action",
    ] {
        assert!(row.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(row.matches("<button").count(), 2, "{html}");
    assert_eq!(row.matches("<input").count(), 1, "{html}");
    assert!(
        !row.contains("aria-selected") && !row.contains("tabindex"),
        "{html}"
    );
    let positions = [
        "astryx-list-item__marker",
        "astryx-item__start",
        "astryx-item__content",
        "astryx-item__end",
    ]
    .map(|part| row.find(part).unwrap());
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
}

#[test]
fn links_forward_precedence_safety_targets_and_exact_rel_tokens() {
    let link = render_component(|| {
        rsx! {
            ListItem { label: "Link", href: "/destination", onclick: |_| {}, target: "_blank",
                rel: "nofollow NOOPENER noreferrer nofollow",
            }
        }
    });
    assert_eq!(link.matches("<a ").count(), 1, "{link}");
    assert!(!link.contains("<button"), "{link}");
    assert!(link.contains("href=\"/destination\""), "{link}");
    assert!(link.contains("target=\"_blank\""), "{link}");
    assert!(
        link.contains("rel=\"nofollow NOOPENER noreferrer nofollow noopener\""),
        "{link}"
    );
    for (target, expected) in [("_self", true), ("other", false)] {
        let html = render_element(
            rsx! { ListItem { label: "Link", href: "/destination", target, rel: "author" } },
        );
        assert_eq!(html.contains(" target="), expected, "{html}");
        assert!(html.contains("rel=\"author\""), "{html}");
    }
    for (href, is_disabled) in [
        ("/destination", true),
        ("javascript:alert(1)", false),
        ("data:text/html,unsafe", false),
    ] {
        let html = render_element(
            rsx! { ListItem { label: "Inert", href, is_disabled, target: "_blank", rel: "author" } },
        );
        for expected in [
            "<a ",
            "role=\"link\"",
            "tabindex=0",
            "aria-disabled=\"true\"",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        for absent in [" href=", " target=", " rel=", "<button"] {
            assert!(!html.contains(absent), "unexpected {absent}: {html}");
        }
    }
}

#[test]
fn disabled_action_is_aria_disabled_not_natively_removed_from_keyboard_navigation() {
    let html = render_component(
        || rsx! { ListItem { label: "Disabled", onclick: |_| {}, is_disabled: true } },
    );
    assert!(html.contains("<button"), "{html}");
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 2, "{html}");
    assert!(html.contains("data-disabled=\"disabled\""), "{html}");
    assert!(
        !html.contains(" disabled=") && !html.contains("tabindex="),
        "{html}"
    );
}

#[test]
fn delegation_ignores_conflicting_actions_and_retains_only_caller_controls() {
    let html = render_component(|| {
        let reference = use_signal(ClickableContainerRef::default);
        rsx! {
            ListItem { label: "Choose", interactive_ref: reference, onclick: |_| {}, href: "/ignored",
                start_content: rsx! { input { r#type: "checkbox", "aria-label": "Choose",
                    onmounted: move |event| reference.read().mount(event),
                } },
                end_content: rsx! { button { "Independent" } },
            }
        }
    });
    assert!(html.starts_with("<li "), "{html}");
    assert!(html.contains("data-pressable-container=\"true\""), "{html}");
    assert!(
        html.contains("<span class=\"astryx-item__content\""),
        "{html}"
    );
    assert_eq!(html.matches("<input").count(), 1, "{html}");
    assert_eq!(html.matches("<button").count(), 1, "{html}");
    for absent in ["<a ", "href=", "tabindex=", "astryx-item__action"] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn showcase_restores_source_actions_and_metadata_states_but_keeps_static_examples() {
    let html = render_component(showcase::ListItemExamples);
    let rows = |id: &str| {
        html.split_once(&format!("id=\"{id}\""))
            .unwrap()
            .1
            .split_once("</ul>")
            .unwrap()
            .0
    };
    for (id, count) in [
        ("list-item-showcase", 4),
        ("list-item-media", 3),
        ("list-item-metadata", 2),
    ] {
        assert_eq!(
            rows(id).matches("astryx-item__action").count(),
            count,
            "{id}: {html}"
        );
    }
    let metadata = rows("list-item-metadata")
        .split("<li ")
        .skip(1)
        .collect::<Vec<_>>();
    assert_eq!(metadata.len(), 3, "{html}");
    assert!(metadata[0].contains("aria-current=\"true\""), "{html}");
    assert!(metadata[0].contains("data-selected=\"selected\""), "{html}");
    assert!(
        !metadata[1].contains("aria-current") && !metadata[1].contains("aria-disabled"),
        "{html}"
    );
    assert!(metadata[2].contains("aria-disabled=\"true\""), "{html}");
    assert!(
        !metadata[2].contains("<button") && !metadata[2].contains("<a "),
        "{html}"
    );
    assert!(
        !rows("list-item-metadata").contains("aria-selected"),
        "{html}"
    );
    for id in ["list-item-basic", "list-item-static", "list-item-alignment"] {
        let content = rows(id);
        for row in content.split("<li ").skip(1) {
            let root_attributes = row.split_once('>').unwrap().0;
            assert!(
                !root_attributes.contains("tabindex"),
                "{id}: row adds a tab stop: {html}"
            );
        }
        for absent in [
            "<button",
            "<a ",
            "aria-current",
            "aria-selected",
            "aria-disabled",
        ] {
            assert!(
                !content.contains(absent),
                "{id}: unexpected {absent}: {html}"
            );
        }
    }
    let avatar_attributes = rows("list-item-static")
        .split_once("class=\"astryx-avatar ")
        .unwrap()
        .1
        .split_once('>')
        .unwrap()
        .0;
    assert!(avatar_attributes.contains("role=\"img\""), "{html}");
    assert!(
        avatar_attributes.contains("tabindex=\"0\""),
        "caller-owned avatar remains keyboard reachable: {html}"
    );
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
