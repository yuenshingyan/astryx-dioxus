use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ScrollAxis, ScrollOverscroll, ScrollableArea, ScrollableAreaRole,
    ScrollableAreaStickyContainment, SpacingStep,
};

#[test]
fn public_defaults_preserve_block_group_chaining_and_sticky_passthrough() {
    assert!(matches!(ScrollAxis::default(), ScrollAxis::Block));
    assert!(matches!(
        ScrollableAreaRole::default(),
        ScrollableAreaRole::Group
    ));
    assert!(matches!(
        ScrollOverscroll::default(),
        ScrollOverscroll::Allow
    ));
    assert!(matches!(
        ScrollableAreaStickyContainment::default(),
        ScrollableAreaStickyContainment::WhenScrollable
    ));
}

#[test]
fn full_bleed_changes_only_viewport_not_content_padding() {
    let render = |is_full_bleed| {
        render_element(rsx! {
            ScrollableArea {
                label: "Files",
                is_full_bleed,
                padding: SpacingStep::Two,
                padding_inline_start: SpacingStep::Four,
                padding_block_end: SpacingStep::Half,
                div { "Unchanged child" }
            }
        })
    };
    let inset = render(false);
    let bleed = render(true);
    let (inset_viewport, inset_content) = inset.split_once('>').unwrap();
    let (bleed_viewport, bleed_content) = bleed.split_once('>').unwrap();
    assert!(!inset_viewport.contains("astryx-scrollable-area--full-bleed"));
    assert!(bleed_viewport.contains("astryx-scrollable-area--full-bleed"));
    assert_eq!(inset_content, bleed_content);
    for expected in [
        "--container-padding-inline-start:var(--spacing-4);",
        "--container-padding-inline-end:var(--spacing-2);",
        "--container-padding-block-start:var(--spacing-2);",
        "--container-padding-block-end:var(--spacing-0-5);",
        "Unchanged child",
    ] {
        assert!(bleed_content.contains(expected), "{bleed_content}");
    }
    assert!(!bleed_viewport.contains("--container-padding-"));
}
