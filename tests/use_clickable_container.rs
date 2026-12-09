use astryx_dioxus::{UseClickableContainerOptions, use_clickable_container_ref};
use dioxus::prelude::*;

#[path = "../examples/showcase/use_clickable_container.rs"]
mod example;

use example::UseClickableContainerExamples;

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dom.render_immediate_to_vec();
    dioxus_ssr::render(&dom)
}

#[test]
fn options_start_enabled_without_an_action_destination_or_delegate() {
    render(|| {
        let options = UseClickableContainerOptions::new(use_clickable_container_ref());
        assert!(!options.is_disabled);
        assert!(options.on_click.is_none());
        assert!(options.href.is_none());
        assert!(options.target.is_none());
        assert!(options.interactive_ref.is_none());
        rsx! { div {} }
    });
}

#[test]
fn story_recipes_name_native_controls_without_assigning_the_surface_a_role() {
    let html = render(UseClickableContainerExamples);
    for (id, tag, name) in [
        ("ucc-quote", "button", "Jump to the quoted message"),
        ("ucc-link", "a", "Open the quoted message"),
    ] {
        let (root, content) = html
            .match_indices(&format!("id=\"{id}\""))
            .next()
            .map(|(offset, _)| &html[html[..offset].rfind('<').unwrap()..])
            .unwrap()
            .split_once('>')
            .unwrap();
        assert!(!root.contains("role=") && !root.contains("tabindex="));
        assert!(root.contains("data-astryx-container-press=\"true\""));
        assert!(root.contains("data-astryx-pressable"));
        assert!(root.contains("astryx-interaction-overlay--background-color"));
        assert!(root.contains("data-astryx-local-press-id"));
        let control = content.split_once(&format!("<{tag} ")).unwrap().1;
        let (attributes, label) = control.split_once('>').unwrap();
        if tag == "button" {
            assert!(attributes.contains("type=\"button\""));
        }
        assert!(attributes.contains("data-astryx-container-action"));
        assert!(label.starts_with(name));
        assert!(!attributes.contains("aria-hidden"));
    }
    assert!(html.contains("href=\"#ucc-message-42\""));
    assert!(html.contains("useClickableContainer — Clickable Project Card"));
}

#[test]
fn proxy_recipe_does_not_opt_into_press_feedback() {
    let html = render(UseClickableContainerExamples);
    let offset = html.find("id=\"ucc-proxy\"").unwrap();
    let root = &html[html[..offset].rfind('<').unwrap()..];
    let attributes = root.split_once('>').unwrap().0;
    assert!(!attributes.contains("data-astryx-pressable"));
    assert!(!attributes.contains("data-astryx-local-press-id"));
    assert!(!attributes.contains("data-astryx-container-press"));
    assert!(!attributes.contains("role=") && !attributes.contains("tabindex="));
}
