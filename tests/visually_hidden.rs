use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{VisuallyHidden, VisuallyHiddenRenderProps};

#[path = "../examples/showcase/visually_hidden.rs"]
mod showcase;

use showcase::VisuallyHiddenExamples;

#[test]
fn default_span_clips_without_implicit_accessibility_or_focus_attributes() {
    let html = render_element(rsx! { VisuallyHidden { "Build state" } });
    assert!(html.starts_with("<span "), "{html}");
    assert!(html.ends_with("Build state</span>"), "{html}");
    for expected in [
        "position:absolute",
        "width:1px",
        "height:1px",
        "margin:-1px",
        "padding:0",
        "overflow:hidden",
        "clip:rect(0,0,0,0)",
        "white-space:nowrap",
        "border-style:none",
        "inset-block-start:0",
        "inset-inline-start:0",
        "pointer-events:none",
        "user-select:none",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    for absent in [
        "role=",
        "aria-",
        " hidden",
        "inert",
        "tabindex",
        "display:",
        "visibility:",
    ] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn fixed_clip_and_native_attributes_survive_ssr() {
    let html = render_element(rsx! {
        VisuallyHidden {
            id: "message", role: "status", aria_live: "polite", aria_atomic: "true", "data-test": "kept",
            style: "display:none", class: "spoof", "className": "raw-spoof", "xstyle": "compat",
            display: "none", position: "static", visibility: "hidden", pointer_events: "auto",
            "Update"
        }
    });
    assert!(html.starts_with("<span"), "{html}");
    for expected in [
        "id=\"message\"",
        "role=\"status\"",
        "aria-live=\"polite\"",
        "aria-atomic=\"true\"",
        "data-test=\"kept\"",
        "clip:rect(0,0,0,0)",
        "Update",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    for absent in [
        "display:",
        "position:static",
        "visibility:",
        "pointer-events:auto",
        "spoof",
        "compat",
        "xstyle",
    ] {
        assert!(!html.contains(absent), "{html}");
    }
    assert_eq!(html.matches(" style=").count(), 1, "{html}");
}

#[test]
fn mixed_case_styling_names_cannot_shadow_the_fixed_style_in_ssr() {
    let html = render_element(rsx! {
        VisuallyHidden {
            "STYLE": "position:static",
            "CLASS": "caller-class",
            "CLASSNAME": "caller-class-name",
            "XStyle": "compat-style",
            "data-style": "kept",
            "Hidden label"
        }
    });
    // HTML ignores duplicate attributes after folding their names to lowercase.
    let normalized = html.to_ascii_lowercase();
    assert_eq!(normalized.matches(" style=").count(), 1, "{html}");
    assert!(normalized.contains(" style=\"position:absolute;"), "{html}");
    assert!(normalized.contains(";clip:rect(0,0,0,0);"), "{html}");
    assert!(html.contains("data-style=\"kept\""), "{html}");
    for absent in [" class=", " classname=", " xstyle="] {
        assert!(!normalized.contains(absent), "{html}");
    }
}

#[test]
fn callers_can_explicitly_hide_content_from_assistive_technology() {
    let html = render_element(
        rsx! { VisuallyHidden { hidden: true, inert: true, aria_hidden: "true", "Removed" } },
    );
    for attribute in [" hidden=", " inert=", " aria-hidden=\"true\""] {
        assert!(html.contains(attribute), "{html}");
    }
}

#[test]
fn caller_renderer_keeps_heading_semantics_without_a_wrapper() {
    fn app() -> Element {
        rsx! {
            VisuallyHidden { as_element: Callback::new(|root: VisuallyHiddenRenderProps| rsx! { h2 { ..root.attributes, {root.children} } }), "Build state" }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.starts_with("<h2")
            && html.contains("clip:rect(0,0,0,0)")
            && html.ends_with("Build state</h2>"),
        "{html}"
    );
    assert!(!html.contains("<span"), "{html}");
}

#[test]
fn mount_and_click_listeners_are_registered_on_the_custom_root() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            VisuallyHidden {
                as_element: Callback::new(|root: VisuallyHiddenRenderProps| rsx! {
                    div { ..root.attributes, {root.children} }
                }),
                id: "custom-hidden-root",
                attributes: vec![onmounted(|_| {}), onclick(|_| {})],
                "Hidden status"
            }
        }
    });
    let mutations = dom.rebuild_to_vec();
    let root_id = mutations
        .edits
        .iter()
        .find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "id",
                value: AttributeValue::Text(value),
                id,
                ..
            } if value == "custom-hidden-root" => Some(*id),
            _ => None,
        })
        .expect("custom root ID mutation");
    for event in ["mounted", "click"] {
        let targets: Vec<_> = mutations
            .edits
            .iter()
            .filter_map(|edit| match edit {
                Mutation::NewEventListener { name, id } if name == event => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(targets, [root_id], "listener target for {event}");
    }
}

#[test]
fn live_region_example_renders_an_initial_polite_block_without_hiding_it_from_at() {
    let html = render_element(rsx! { VisuallyHiddenExamples {} });
    let (before_id, after_id) = html.split_once("id=\"vh-live\"").expect("task live region");
    let (_, earlier_attributes) = before_id.rsplit_once('<').expect("live region root");
    let (later_attributes, content) = after_id.split_once('>').expect("end of root tag");
    let attributes = format!("{earlier_attributes}{later_attributes}");

    assert!(attributes.starts_with("div "), "{attributes}");
    assert!(attributes.contains("aria-live=\"polite\""), "{attributes}");
    assert!(attributes.contains("clip:rect(0,0,0,0)"), "{attributes}");
    for absent in [" aria-hidden=", " hidden=", " inert="] {
        assert!(!attributes.contains(absent), "{attributes}");
    }
    assert!(content.starts_with("Task moved to Backlog</div>"), "{html}");
}

#[test]
fn showcase_renders_a_hidden_label_and_separate_polite_result_count() {
    let html = render_element(rsx! { VisuallyHiddenExamples {} });
    let (before_button_id, after_button_id) =
        html.split_once("id=\"vh-filter\"").expect("filter button");
    let (_, button_attrs) = before_button_id
        .rsplit_once("<button")
        .expect("native button root");
    let (button, _) = after_button_id
        .split_once("</button>")
        .expect("end of filter button");
    assert!(button.contains("aria-hidden=\"true\""), "{button}");
    assert!(button.contains("clip:rect(0,0,0,0)"), "{button}");
    assert!(
        button.ends_with("Show passing builds only</span>"),
        "{button}"
    );
    assert!(
        !button_attrs.contains("aria-label") && !button.contains("aria-label"),
        "{button_attrs}{button}"
    );
    let (before_region_id, after_region_id) =
        html.split_once("id=\"vh-results\"").expect("result count");
    let (_, region_attrs) = before_region_id.rsplit_once("<div").expect("block root");
    let (region, _) = after_region_id
        .split_once("</div>")
        .expect("end of block root");
    let region = format!("{region_attrs}{region}");
    assert!(
        region.contains("aria-live=\"polite\"") && region.ends_with(">2 build results"),
        "{region}"
    );
}
