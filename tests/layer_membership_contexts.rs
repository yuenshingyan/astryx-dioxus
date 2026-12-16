use astryx_dioxus::{
    Collapsible, CollapsibleGroup, CollapsibleGroupDensity, CollapsibleGroupValue,
    LayerContentBoundary, RadioList, RadioListItem,
};
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

#[path = "../examples/showcase/layer_membership_contexts.rs"]
mod source_showcase;

fn tag<'a>(html: &'a str, id: &str) -> &'a str {
    let at = html.find(&format!("id=\"{id}\"")).expect("element ID");
    let start = html[..at].rfind('<').expect("tag start");
    let end = at + html[at..].find('>').expect("tag end");
    &html[start..=end]
}

#[test]
fn layer_clears_disclosure_presentation_but_preserves_group_coordination() {
    let html = render_element(rsx! {
        CollapsibleGroup { has_dividers: true, density: CollapsibleGroupDensity::Compact,
            value: CollapsibleGroupValue::Single(Some("shared".into())),
            LayerContentBoundary {
                Collapsible { id: "layer-disclosure", value: "shared", is_open: false,
                    trigger: rsx! { "Coordinated disclosure" }, "Content"
                }
            }
        }
    });
    let layer = tag(&html, "layer-disclosure");
    assert!(!layer.contains("data-density"), "{layer}");
    assert!(!layer.contains("data-divided"), "{layer}");
    assert!(
        html.contains("aria-expanded=\"true\""),
        "shared coordination must remain active: {html}"
    );
}

#[test]
fn single_and_multiple_coordination_keep_distinct_values_across_a_boundary() {
    for (value, is_outer_open) in [
        (CollapsibleGroupValue::Single(Some("layer".into())), false),
        (
            CollapsibleGroupValue::Multiple(vec!["outer".into(), "layer".into()]),
            true,
        ),
    ] {
        let html = render_element(rsx! {
            CollapsibleGroup { value,
                Collapsible { id: "distinct-outer", value: "outer", trigger: rsx! { "Outer" }, "Outer body" }
                LayerContentBoundary {
                    Collapsible { id: "distinct-layer", value: "layer", is_open: false, trigger: rsx! { "Layer" }, "Layer body" }
                }
            }
        });
        for (id, is_expected_open) in [("distinct-outer", is_outer_open), ("distinct-layer", true)]
        {
            let at = html.find(&format!("id=\"{id}\"")).expect("disclosure ID");
            let trigger = html[at..]
                .split_once("<button ")
                .expect("trigger")
                .1
                .split('>')
                .next()
                .expect("trigger tag");
            assert!(
                trigger.contains(&format!("aria-expanded=\"{is_expected_open}\"")),
                "{html}"
            );
        }
    }
}

#[test]
fn layer_radio_item_requires_a_content_local_group_instead_of_outer_membership() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ErrorBoundary { handle_error: |_| rsx! { output { id: "missing-local-radio-owner", "Local RadioList required" } },
                RadioList { label: "Outer", html_name: "outer-radio", is_disabled: true, disabled_message: "Outer reason",
                    LayerContentBoundary { RadioListItem { label: "Detached", value: "detached" } }
                }
            }
        }
    });
    dom.rebuild_in_place();
    // The child reports its recoverable error after the boundary's first render.
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("id=\"missing-local-radio-owner\""), "{html}");
    assert!(
        !html.contains("type=\"radio\""),
        "an outer group must not acquire a layer radio: {html}"
    );
}

#[test]
fn actual_showcase_preserves_inner_owners_and_catches_each_missing_local_owner() {
    let mut dom = VirtualDom::new(source_showcase::LayerMembershipContextExamples);
    dom.rebuild_in_place();
    dom.render_immediate_to_vec();
    let html = render(&dom);
    for id in [
        "membership-missing-radio-owner",
        "membership-deep-missing-owner",
    ] {
        assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
    }
    for id in ["membership-layer-disclosure", "membership-deep-disclosure"] {
        let opening = tag(&html, id);
        assert!(!opening.contains("data-density"), "{opening}");
        assert!(!opening.contains("data-divided"), "{opening}");
    }
    assert!(tag(&html, "membership-outer-disclosure").contains("data-density=\"compact\""));
    assert!(tag(&html, "membership-inner-disclosure").contains("data-density=\"balanced\""));
    let inputs: Vec<_> = html
        .split("<input ")
        .skip(1)
        .map(|tail| tail.split('>').next().expect("input tag"))
        .collect();
    assert_eq!(
        inputs
            .iter()
            .filter(|tag| tag.contains("name=\"membership-outer-radio\""))
            .count(),
        2
    );
    for (name, count) in [("membership-inner-radio", 2), ("membership-deep-radio", 1)] {
        let local: Vec<_> = inputs
            .iter()
            .filter(|tag| tag.contains(&format!("name=\"{name}\"")))
            .collect();
        assert_eq!(local.len(), count);
        for input in local {
            assert!(!input.contains("aria-disabled"), "{input}");
            assert!(!input.contains("aria-describedby"), "{input}");
            assert!(!input.contains(" disabled"), "{input}");
        }
    }
    assert!(!html.contains("value=\"detached\""));
    assert!(!html.contains("value=\"deep-detached\""));
}
