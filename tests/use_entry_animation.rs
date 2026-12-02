use astryx_dioxus::{EntryAnimationPreset, use_entry_animation, use_entry_animation_scope};
use dioxus::prelude::*;
use dioxus_ssr::{pre_render, render};

#[path = "../examples/showcase/use_entry_animation.rs"]
mod showcase;

use showcase::UseEntryAnimationExamples;

#[test]
fn slide_down_is_the_default_preset() {
    assert_eq!(
        EntryAnimationPreset::default(),
        EntryAnimationPreset::SlideDown
    );
}

#[test]
fn server_has_no_entry_style_even_with_the_scope_enabled() {
    fn initial_content() -> Element {
        use_entry_animation_scope();
        rsx! { ScopedChild {} }
    }

    #[component]
    fn ScopedChild() -> Element {
        let default_style = use_entry_animation(None);
        let slide_down_style = use_entry_animation(Some(EntryAnimationPreset::SlideDown));
        let slide_up_style = use_entry_animation(Some(EntryAnimationPreset::SlideUp));
        let fade_in_style = use_entry_animation(Some(EntryAnimationPreset::FadeIn));
        let scale_in_style = use_entry_animation(Some(EntryAnimationPreset::ScaleIn));
        assert_eq!(
            [
                default_style,
                slide_down_style,
                slide_up_style,
                fade_in_style,
                scale_in_style,
            ],
            [None; 5]
        );
        rsx! { div { class: "existing", "Visible on the server" } }
    }

    let mut dom = VirtualDom::new(initial_content);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains(r#"class="existing">Visible on the server"#));
}

#[test]
fn prerender_keeps_the_initial_hydration_node_and_its_resting_style() {
    let mut dom = VirtualDom::new(UseEntryAnimationExamples);
    dom.rebuild_in_place();
    let html = pre_render(&dom);
    let initial = html
        .split('<')
        .find(|tag| tag.starts_with("div ") && tag.contains(r#"class="entry-example-content""#))
        .and_then(|tag| tag.split_once('>').map(|(attrs, _)| attrs))
        .expect("initial entry example");
    assert!(initial.contains(r#"data-node-hydration=""#), "{initial}");
    assert!(
        initial.contains(r#"style="padding-block: var(--spacing-2)""#),
        "{initial}"
    );
    assert!(!initial.contains("animation"), "{initial}");
}

#[test]
fn examples_render_initial_content_and_accessible_controls_without_inserting_messages() {
    let mut dom = VirtualDom::new(UseEntryAnimationExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "Validation message",
        "Toast",
        "Expanding section",
        "This content is already present on page load and does not animate.",
        r#"for="entry-email""#,
        r#"aria-describedby="entry-email-error""#,
        r#"role="alert""#,
        r#"role="status""#,
        r#"aria-controls="entry-details""#,
    ] {
        assert!(html.contains(expected), "expected {expected}");
    }
    for absent in [
        "Enter a valid email address.",
        "Your changes were saved.",
        "Your changes are synced to this device.",
    ] {
        assert!(!html.contains(absent), "unexpected {absent}");
    }
}
