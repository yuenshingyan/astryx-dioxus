use astryx_dioxus::use_press_feedback;
use dioxus::prelude::*;

#[path = "../examples/showcase/use_press_feedback.rs"]
mod example;

use example::UsePressFeedbackExamples;

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn bindings_mark_each_surface_without_adding_semantics_or_paint() {
    let html = render(|| {
        let first = use_press_feedback();
        let second = use_press_feedback();
        rsx! {
            button { r#type: "button", onmounted: first.on_mounted, ..first.attributes, "First" }
            a { href: "#second", onmounted: second.on_mounted, ..second.attributes, "Second" }
        }
    });
    assert_eq!(html.matches("data-astryx-pressable=\"\"").count(), 2);
    let ids: Vec<_> = html
        .split("data-astryx-local-press-id=\"")
        .skip(1)
        .map(|suffix| suffix.split_once('"').unwrap().0)
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    assert!(!html.contains("data-astryx-press="));
    assert!(!html.contains("role=\"") && !html.contains("tabindex=\""));
    assert!(html.contains("href=\"#second\""));
}

#[test]
fn pressable_card_names_the_action_and_marks_the_paint_owner() {
    let html = render(UsePressFeedbackExamples);
    assert!(html.contains("usePressFeedback — Pressable Card"));
    let card = html
        .split("<div ")
        .filter_map(|section| section.split_once('>').map(|(attributes, _)| attributes))
        .find(|attributes| attributes.contains("aria-label=\"Flip card\""))
        .expect("accessible Card root");
    for token in [
        "astryx-card ",
        "astryx-interaction-overlay--background-image",
        "data-astryx-pressable=\"\"",
        "role=\"button\"",
        "tabindex=\"0\"",
        "aria-pressed=\"false\"",
    ] {
        assert!(card.contains(token), "Card root is missing {token}");
    }
    assert!(html.contains("Q ♥"));
}
