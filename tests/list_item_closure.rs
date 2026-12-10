use dioxus::dioxus_core::consume_context_from_scope;
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{ItemAlign, ItemLabel, List, ListDensity, ListEdge, ListItem};

#[component]
fn UnkeyedUpdates() -> Element {
    let phase = use_context_provider(|| Signal::new(0_u8));
    let labels = match phase() {
        0 => vec!["Alpha", "Beta"],
        1 => vec!["Beta", "Alpha", "Gamma"],
        _ => vec!["Gamma"],
    };
    rsx! {
        List {
            for label in labels {
                ListItem { label }
            }
        }
    }
}

#[test]
fn unkeyed_list_items_insert_reorder_and_remove_on_the_next_render_without_handles() {
    let mut dom = VirtualDom::new(UnkeyedUpdates);
    dom.rebuild_in_place();
    let mut phase = dom
        .in_runtime(|| consume_context_from_scope::<Signal<u8>>(ScopeId::APP).expect("test phase"));
    for (next_phase, labels) in [
        (0, vec!["Alpha", "Beta"]),
        (1, vec!["Beta", "Alpha", "Gamma"]),
        (2, vec!["Gamma"]),
    ] {
        if next_phase != 0 {
            dom.in_runtime(|| phase.set(next_phase));
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        let rows = html.split("<li ").skip(1).collect::<Vec<_>>();
        assert_eq!(rows.len(), labels.len(), "{html}");
        for (row, label) in rows.iter().zip(&labels) {
            assert!(row.contains(&format!(">{label}</span>")), "{html}");
        }
        for absent in ["<button", "<a ", "tabindex", "data-item-key", "animation:"] {
            assert!(!html.contains(absent), "unexpected {absent}: {html}");
        }
    }
}

#[test]
fn list_item_inherits_each_density_and_edge_for_every_alignment() {
    for (density, density_name) in [
        (ListDensity::Compact, "compact"),
        (ListDensity::Balanced, "balanced"),
        (ListDensity::Spacious, "spacious"),
    ] {
        for (edge, edge_class) in [
            (ListEdge::Padded, None),
            (ListEdge::Flush, Some("astryx-list-item--flush")),
            (ListEdge::Outset, Some("astryx-list-item--outset")),
            (ListEdge::Bleed, Some("astryx-list-item--bleed")),
        ] {
            for (align, align_name) in [
                (ItemAlign::Center, "center"),
                (ItemAlign::Start, "start"),
                (ItemAlign::FirstLine, "first-line"),
            ] {
                let html = render_element(rsx! {
                    List { density, edge,
                        ListItem { label: "Inherited row", align }
                    }
                });
                let row = html.split_once("<li ").unwrap().1;
                assert!(
                    row.contains(&format!("data-density=\"{density_name}\"")),
                    "{html}"
                );
                assert!(
                    row.contains(&format!("data-align=\"{align_name}\"")),
                    "{html}"
                );
                assert_eq!(
                    row.matches("astryx-list-item--").count(),
                    usize::from(edge_class.is_some()),
                    "{html}"
                );
                if let Some(edge_class) = edge_class {
                    assert!(row.contains(edge_class), "{html}");
                }
                assert!(!row.contains("data-color="), "{html}");
                assert!(!row.contains("data-size="), "{html}");
            }
        }
    }
}

#[test]
fn standalone_list_item_defaults_have_no_state_or_optional_anatomy() {
    let html = render_element(rsx! { ListItem { label: "Required label" } });
    assert!(html.starts_with("<li "), "{html}");
    for attribute in [
        "data-align=\"center\"",
        "data-density=\"balanced\"",
        "data-clamp=\"single\"",
    ] {
        assert!(html.contains(attribute), "{html}");
    }
    for absent in [
        "astryx-list-item--",
        "astryx-list-item__marker",
        "astryx-item__description",
        "astryx-item__start",
        "astryx-item__end",
        "aria-disabled",
        "aria-current",
        "aria-selected",
        "tabindex",
        "<button",
        "<a ",
    ] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
    assert!(html.contains("Required label</span>"), "{html}");
}

#[test]
fn list_item_keeps_rich_clamping_and_slot_anatomy_caller_owned() {
    let html = render_element(rsx! {
        ListItem {
            label: ItemLabel::Rich(rsx! { strong { style: "white-space:normal", "Rich label" } }),
            description: Some(ItemLabel::Rich(rsx! {
                em { style: "display:-webkit-box;-webkit-line-clamp:2", "Rich description" }
            })),
            start_content: rsx! { span { "data-content": "avatar", "AL" } },
            end_content: rsx! {
                span { "data-content": "badge", "New" }
                span { "data-content": "chevron", "›" }
                span { "data-content": "count", "3" }
                time { datetime: "2026-10-31", "Oct 31" }
            },
        }
    });
    assert!(!html.contains("data-clamp="), "{html}");
    assert!(html.contains("white-space:normal"), "{html}");
    assert!(html.contains("-webkit-line-clamp:2"), "{html}");
    let start = html.find("astryx-item__start").unwrap();
    let avatar = html.find("data-content=\"avatar\"").unwrap();
    let label = html.find("astryx-item__label").unwrap();
    let description = html.find("astryx-item__description").unwrap();
    let end = html.find("astryx-item__end").unwrap();
    assert!(
        start < avatar && avatar < label && label < description && description < end,
        "{html}"
    );
    for content in ["badge", "chevron", "count"] {
        assert!(
            html.find(&format!("data-content=\"{content}\"")).unwrap() > end,
            "{html}"
        );
    }
    assert!(
        html.contains("<time datetime=\"2026-10-31\">Oct 31</time>"),
        "{html}"
    );
}
