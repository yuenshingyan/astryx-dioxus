use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{IndicatorSize, RadioIndicator, RadioIndicatorState};

#[path = "../examples/showcase/radio_indicator.rs"]
mod showcase;

use showcase::RadioIndicatorExamples;

#[test]
fn unchecked_retains_decorative_circle_without_a_dot() {
    let html = render_element(rsx! {
        RadioIndicator { state: RadioIndicatorState::Unchecked, id: "radio", "aria-hidden": "false", "data-checked": "spoof" }
    });
    for expected in ["id=\"radio\"", "data-size=\"md\"", "aria-hidden=\"true\""] {
        assert!(html.contains(expected), "{html}");
    }
    for absent in [
        "data-checked",
        "data-disabled",
        "indicator-dot",
        "role=",
        "tabindex=",
        "<input",
    ] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn checked_reflects_state_and_size_and_composes_caller_styles() {
    let html = render_element(rsx! {
        RadioIndicator { state: RadioIndicatorState::Checked, size: IndicatorSize::Small,
            is_disabled: true, class: "host-mark", style: "margin:2px", "data-note": "kept" }
    });
    for expected in [
        "astryx-radio-indicator host-mark",
        "data-checked=\"checked\"",
        "data-disabled=\"disabled\"",
        "data-note=\"kept\"",
        "margin:2px",
        "astryx-radio-indicator-dot",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert_eq!(html.matches("data-size=\"sm\"").count(), 2);
}

#[test]
fn showcase_renders_the_checked_medium_source_example() {
    let html = render_element(rsx! { RadioIndicatorExamples {} });
    let source = html
        .split_once("id=\"radio-source-example\"")
        .unwrap()
        .1
        .split_once("</div>")
        .unwrap()
        .0;
    assert!(source.contains("data-checked=\"checked\""), "{source}");
    assert!(source.contains("astryx-radio-indicator-dot"), "{source}");
    assert_eq!(source.matches("data-size=\"md\"").count(), 2, "{source}");
}

#[test]
fn replacement_keeps_circle_and_supersedes_dot_in_either_state() {
    let html = render_element(rsx! {
        RadioIndicator { state: RadioIndicatorState::Checked, replacement: rsx! {} }
        RadioIndicator { state: RadioIndicatorState::Unchecked, replacement: rsx! { "Pending" } }
        RadioIndicator { state: RadioIndicatorState::Checked, replacement: rsx! { span { id: "empty-container" } } }
        RadioIndicator { state: RadioIndicatorState::Checked, replacement: rsx! { "0" } }
    });
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 4);
    for expected in ["Pending", "id=\"empty-container\"", ">0</span>"] {
        assert!(html.contains(expected), "{html}");
    }
    assert!(!html.contains("indicator-dot"));
}

#[test]
fn absent_or_empty_scalar_children_keep_the_dot() {
    let absent: Option<&str> = None;
    let is_pending = false;
    let pending = is_pending.then(|| rsx! { "Pending" });
    let empty_text = String::new();
    let html = render_element(rsx! {
        RadioIndicator { state: RadioIndicatorState::Checked, {absent} }
        RadioIndicator { state: RadioIndicatorState::Checked, children: pending }
        RadioIndicator { state: RadioIndicatorState::Checked, "" }
        RadioIndicator { state: RadioIndicatorState::Checked, {empty_text} }
    });
    assert_eq!(
        html.matches("astryx-radio-indicator-dot").count(),
        4,
        "{html}"
    );
}

#[component]
fn EmptyMark() -> Element {
    rsx! {}
}

#[test]
fn replacement_children_are_not_inspected_recursively() {
    let empty = rsx! {};
    let html = render_element(rsx! {
        RadioIndicator { state: RadioIndicatorState::Checked, EmptyMark {} }
        RadioIndicator { state: RadioIndicatorState::Checked, {empty} }
        RadioIndicator { state: RadioIndicatorState::Checked, span { id: "empty-child" } }
        RadioIndicator { state: RadioIndicatorState::Checked, "0" }
        RadioIndicator { state: RadioIndicatorState::Unchecked, "Pending" }
    });
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 5, "{html}");
    assert!(html.contains("id=\"empty-child\""), "{html}");
    assert!(html.contains(">0</span>"), "{html}");
    assert!(html.contains(">Pending</span>"), "{html}");
    assert!(!html.contains("indicator-dot"), "{html}");
}

#[test]
fn renderable_children_take_priority_over_explicit_replacement() {
    let html = render_element(rsx! {
        RadioIndicator { state: RadioIndicatorState::Checked, replacement: rsx! { "Legacy" }, "Child" }
    });
    assert!(html.contains(">Child</span>"), "{html}");
    assert!(!html.contains("Legacy"), "{html}");
}
