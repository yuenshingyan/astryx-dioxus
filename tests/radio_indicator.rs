use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{CheckIndicator, IndicatorSize, RadioIndicator, RadioIndicatorState};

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
fn every_radio_state_is_decorative_and_disabled_is_only_visual() {
    for state in [RadioIndicatorState::Unchecked, RadioIndicatorState::Checked] {
        for size in [IndicatorSize::Small, IndicatorSize::Medium] {
            for is_disabled in [false, true] {
                let html = render_element(rsx! {
                    RadioIndicator { state, size, is_disabled, "aria-hidden": "false" }
                });
                assert!(html.starts_with("<span"), "{html}");
                assert_eq!(html.matches("aria-hidden=\"true\"").count(), 1, "{html}");
                assert!(!html.contains("aria-hidden=\"false\""), "{html}");
                assert_eq!(html.contains("data-disabled="), is_disabled, "{html}");
                for absent in [
                    "<input",
                    "role=",
                    "tabindex=",
                    "aria-checked=",
                    "aria-disabled=",
                    " disabled=",
                    "autofocus=",
                    "onkeydown=",
                    "onkeyup=",
                ] {
                    assert!(!html.contains(absent), "{absent}: {html}");
                }
            }
        }
    }
}

#[test]
fn radio_visual_can_draw_where_the_default_unchecked_check_draws_nothing() {
    let check = render_element(rsx! { CheckIndicator { state: RadioIndicatorState::Unchecked } });
    let radio = render_element(rsx! { RadioIndicator { state: RadioIndicatorState::Unchecked } });
    assert!(!check.contains("<span"), "{check}");
    assert!(!check.contains("<svg"), "{check}");
    assert!(radio.contains("class=\"astryx-radio-indicator "), "{radio}");
    assert!(radio.contains("aria-hidden=\"true\""), "{radio}");
    assert!(!radio.contains("astryx-radio-indicator-dot"), "{radio}");
    // Direct composition verifies the visual, not theme registry installation.
}

#[test]
fn showcase_distinguishes_css_restyling_from_family_replacement() {
    let html = render_element(rsx! { RadioIndicatorExamples {} });
    for expected in [
        "#radio-restyle .astryx-radio-indicator { border-width: 2px; }",
        "#radio-restyle .astryx-radio-indicator-dot { border-radius: 2px; }",
        "href=\"#ci-star\"",
        "See BrandCheckbox in the CheckboxIndicator showcase.",
        "not a new radio state or a theme-installed override",
        "empty circle even on unselected options",
        "does not install a theme override",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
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
