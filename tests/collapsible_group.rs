use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Collapsible, CollapsibleGroup, CollapsibleGroupValue};

#[path = "../examples/showcase/collapsible_group.rs"]
mod showcase;

use showcase::CollapsibleGroupExamples;

#[test]
fn nearest_group_owns_named_items_and_nested_panels_reset_presentation() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CollapsibleGroup { has_dividers: true, value: CollapsibleGroupValue::Single(Some("outer".into())),
                Collapsible { value: "outer", is_open: false, trigger: rsx! { "Outer" },
                    CollapsibleGroup { class: "no-wrapper-chrome", value: CollapsibleGroupValue::Multiple(vec!["inner".into()]),
                        Collapsible { value: "inner", trigger: rsx! { "Inner" }, "Inner panel" }
                        Collapsible { value: "outer", trigger: rsx! { "Not selected" }, "Closed panel" }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("aria-expanded=\"true\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-expanded=\"false\"").count(), 1, "{html}");
    assert_eq!(html.matches("data-divided").count(), 1, "{html}");
    assert!(!html.contains("no-wrapper-chrome"), "{html}");
}

#[test]
fn catalog_arrangements_render_cards_and_three_independent_density_groups() {
    let mut dom = VirtualDom::new(CollapsibleGroupExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (cards, density_groups) = html.split_once("CollapsibleGroup — Density").unwrap();

    assert_eq!(cards.matches("class=\"astryx-card ").count(), 3);
    assert!(!cards.contains("class=\"astryx-collapsible-group"));
    assert_eq!(cards.matches("aria-expanded=\"true\"").count(), 1);
    assert_eq!(cards.matches("aria-expanded=\"false\"").count(), 2);
    for (card, title) in cards
        .split("class=\"astryx-card ")
        .skip(1)
        .zip(["Shipping", "Returns", "Payment"])
    {
        assert!(card.contains(title), "{card}");
        let expanded = title == "Shipping";
        assert!(
            card.contains(&format!("aria-expanded=\"{expanded}\"")),
            "{card}"
        );
    }

    let groups = density_groups
        .split("class=\"astryx-collapsible-group ")
        .skip(1);
    assert_eq!(groups.clone().count(), 3);
    for (group, density) in groups.zip(["compact", "balanced", "spacious"]) {
        assert_eq!(
            group
                .matches(&format!("data-density=\"{density}\""))
                .count(),
            4,
            "{group}"
        );
        assert_eq!(group.matches("data-divided=\"true\"").count(), 3, "{group}");
        assert_eq!(
            group.matches("aria-expanded=\"true\"").count(),
            1,
            "{group}"
        );
        assert_eq!(
            group.matches("aria-expanded=\"false\"").count(),
            2,
            "{group}"
        );
        for title in ["Region", "Retention", "Audit log"] {
            assert!(group.contains(title), "{group}");
        }
    }
}
