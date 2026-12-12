use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::EmptyState;

#[path = "../examples/showcase/empty_state.rs"]
mod showcase;

use showcase::EmptyStateExamples;

#[test]
fn title_only_uses_default_heading_and_omits_all_optional_parts() {
    let html = render_element(rsx! { EmptyState { title: "No saved searches" } });
    assert!(
        html.contains("<h3 class=\"astryx-empty-state-title\">No saved searches</h3>"),
        "{html}"
    );
    for absent in [
        "data-variant=",
        "aria-hidden=",
        "astryx-empty-state-description",
        "astryx-empty-state__actions",
        "role=",
        "aria-live=",
        "<button",
    ] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn actual_showcase_patterns_have_specific_messages_and_next_steps_not_alerts() {
    let html = render_element(rsx! { EmptyStateExamples {} });
    for (id, title, description, actions) in [
        (
            "showcase",
            "No results found",
            "Try adjusting your search or filters to find what you need.",
            &["Clear filters"][..],
        ),
        (
            "actions",
            "No results found",
            "Try adjusting your search terms or clearing filters to see more results.",
            &["Go back", "Clear filters"][..],
        ),
        (
            "compact",
            "No notifications",
            "You're all caught up. New notifications will appear here.",
            &["Settings", "Refresh"][..],
        ),
        (
            "list",
            "No recent projects",
            "Projects you open will appear here. Create a project to get started.",
            &["Go to project setup"][..],
        ),
        (
            "onboarding",
            "No projects yet",
            "Create your first project to start organizing your work. You can invite team members after.",
            &["Import", "Create project"][..],
        ),
    ] {
        let marker = format!("id=\"empty-state-{id}\"");
        let (_, rest) = html.split_once(&marker).expect("named pattern exists");
        let pattern = rest.split("id=\"empty-state-").next().expect("pattern");
        let heading = pattern.find(title).expect("specific title");
        // Compare serialized text, not raw copy: SSR escapes the apostrophe in
        // the compact recipe's "You're" while the browser exposes decoded text.
        let expected_copy = render_element(rsx! { "{description}" });
        let copy = pattern.find(expected_copy.as_str()).unwrap_or_else(|| {
            panic!("{id}: missing supporting guidance {expected_copy}: {pattern}")
        });
        let controls = pattern
            .find("astryx-empty-state__actions")
            .expect("next-step controls");
        assert!(heading < copy && copy < controls, "{id}: {pattern}");
        for action in actions {
            assert!(pattern[controls..].contains(action), "{id}: {action}");
        }
        assert!(!pattern.contains("role=\"alert\""), "{id}: {pattern}");
        // Caller-owned Buttons have their own polite status regions. Only the
        // EmptyState message (before the action slot) must not be a live region.
        assert!(
            !pattern[..controls].contains("aria-live="),
            "{id}: {pattern}"
        );
        if id == "showcase" {
            assert!(pattern[controls..].contains("role=\"status\""));
            assert!(pattern[controls..].contains("aria-live=\"polite\""));
        }
        if id == "list" {
            assert!(pattern.contains("href=\"#empty-state-container\""));
        }
    }
}

#[test]
fn named_recipes_preserve_action_variants_sizes_and_order() {
    let html = render_element(rsx! { EmptyStateExamples {} });
    for (id, controls) in [
        ("showcase", &[("Clear filters", "secondary", "md")][..]),
        (
            "actions",
            &[
                ("Go back", "secondary", "md"),
                ("Clear filters", "primary", "md"),
            ][..],
        ),
        (
            "compact",
            &[
                ("Settings", "secondary", "sm"),
                ("Refresh", "primary", "sm"),
            ][..],
        ),
        (
            "onboarding",
            &[
                ("Import", "secondary", "md"),
                ("Create project", "primary", "md"),
            ][..],
        ),
    ] {
        let marker = format!("id=\"empty-state-{id}\"");
        let (_, rest) = html.split_once(&marker).expect("named recipe");
        let pattern = rest.split("id=\"empty-state-").next().expect("recipe");
        let buttons: Vec<_> = pattern
            .split("<button")
            .skip(1)
            .map(|button| button.split_once("</button>").expect("button end").0)
            .collect();
        assert_eq!(buttons.len(), controls.len(), "{id}: {pattern}");
        for (button, (label, variant, size)) in buttons.iter().zip(controls) {
            assert!(button.contains(label), "{id}: {button}");
            assert!(
                button.contains(&format!("data-variant=\"{variant}\"")),
                "{id}: {button}"
            );
            assert!(
                button.contains(&format!("data-size=\"{size}\"")),
                "{id}: {button}"
            );
            assert!(!button.contains(" disabled="), "{id}: {button}");
        }
    }
}
