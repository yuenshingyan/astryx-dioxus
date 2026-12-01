use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[path = "../examples/showcase/stack.rs"]
mod patterns;
#[path = "../src/toast/pattern.rs"]
mod toast_pattern;

use patterns::StackExamples;

#[test]
fn directions_has_three_noninteractive_tokens_per_axis() {
    let html = render_element(rsx! { StackExamples {} });
    let (_, patterns) = html.split_once("id=\"st-directions\"").unwrap();
    let (directions, _) = patterns.split_once("Stack — Fill Item").unwrap();

    assert_eq!(directions.matches("data-color=\"default\"").count(), 6);
    assert_eq!(directions.matches("data-size=\"md\"").count(), 6);
    for label in ["Horizontal", "Vertical"] {
        assert_eq!(directions.matches(&format!(">{label}</span>")).count(), 3);
    }
    for unexpected in ["<button", "<a ", "tabindex=", "data-wrap="] {
        assert!(!directions.contains(unexpected), "{directions}");
    }
}

#[test]
fn fill_item_has_named_focusable_avatars_without_redundant_descriptions() {
    let html = render_element(rsx! { StackExamples {} });
    let (_, patterns) = html.split_once("id=\"st-fill\"").unwrap();
    let (fill, _) = patterns.split_once("id=\"st-pattern-action\"").unwrap();

    assert_eq!(fill.matches("data-size=\"static\"").count(), 6);
    assert_eq!(fill.matches("data-size=\"fill\"").count(), 3);
    for name in ["Olivia Chen", "Marcus Rivera", "Aisha Patel"] {
        assert!(fill.contains(&format!("aria-label=\"{name}\"")));
    }
    assert_eq!(fill.matches("role=\"img\"").count(), 3);
    assert_eq!(fill.matches("tabindex=\"0\"").count(), 3);
    assert_eq!(fill.matches("role=\"tooltip\"").count(), 3);
    assert!(!fill.contains("<img"));
    assert!(!fill.contains("aria-describedby"));
    assert!(html.contains("role=\"status\""));
}
