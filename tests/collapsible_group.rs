use dioxus::core::{AttributeValue, Mutation};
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
fn only_the_divided_wrapper_receives_root_props_and_mount_listener() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CollapsibleGroup {
                id: "plain", class: "plain-class", style: "color:green", "data-testid": "plain-test",
                onmounted: |_| {},
                button { "Plain child" }
            }
            CollapsibleGroup {
                has_dividers: true,
                id: "divided", class: "divided-class", style: "color:blue", "data-testid": "divided-test",
                onmounted: |_| {},
                button { "Divided child" }
            }
        }
    });
    let mutations = dom.rebuild_to_vec();
    let wrapper = mutations.edits.iter().find_map(|edit| match edit {
        Mutation::SetAttribute {
            name: "id",
            value: AttributeValue::Text(value),
            id,
            ..
        } if value == "divided" => Some(*id),
        _ => None,
    });
    let mounted = mutations
        .edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if *name == "mounted" => Some(*id),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(mounted, [wrapper.expect("divided wrapper")]);

    let html = render(&dom);
    assert_eq!(
        html.matches("class=\"astryx-collapsible-group ").count(),
        1,
        "{html}"
    );
    assert!(html.starts_with("<button>Plain child</button>"), "{html}");
    for expected in [
        "divided-class",
        "color:blue",
        "data-testid=\"divided-test\"",
        "data-density=\"balanced\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    for discarded in ["id=\"plain\"", "plain-class", "color:green", "plain-test"] {
        assert!(!html.contains(discarded), "unexpected {discarded}: {html}");
    }
}

#[test]
fn default_selection_is_empty_for_named_items_but_does_not_own_unnamed_items() {
    assert!(matches!(
        CollapsibleGroupValue::default(),
        CollapsibleGroupValue::Single(None)
    ));
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CollapsibleGroup {
                Collapsible { value: "named", trigger: rsx! { "Grouped item" }, "Grouped panel" }
                Collapsible { trigger: rsx! { "Standalone item" }, "Standalone panel" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (named, unnamed) = html.split_once("Grouped item").unwrap();
    assert!(named.contains("aria-expanded=\"false\""), "{html}");
    assert!(unnamed.contains("aria-expanded=\"true\""), "{html}");
    assert!(!html.contains("data-density"), "{html}");
    assert!(!html.contains("data-divided"), "{html}");
}

#[test]
fn catalog_arrangements_render_cards_and_three_independent_density_groups() {
    let mut dom = VirtualDom::new(CollapsibleGroupExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (cards, rest) = html.split_once("CollapsibleGroup — Density").unwrap();
    let (density_groups, controlled) = rest.split_once("Controlled group").unwrap();

    assert_eq!(cards.matches("class=\"astryx-card ").count(), 3);
    assert_eq!(cards.matches("data-chevron-position=\"end\"").count(), 3);
    assert_eq!(
        controlled
            .matches("data-chevron-position=\"start\"")
            .count(),
        1
    );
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
