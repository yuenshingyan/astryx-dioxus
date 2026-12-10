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
fn every_padding_prop_accepts_every_step_and_publishes_its_affected_edges() {
    let edges = ["inline-start", "inline-end", "block-start", "block-end"];
    for (step, token) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0-5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1-5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        // Uniform, both axes, then each edge: all 77 public prop/value pairs.
        for prop in 0..7 {
            let html = render_element(rsx! {
                ScrollableArea {
                    label: "Spacing matrix",
                    padding: if prop == 0 { step } else { SpacingStep::Zero },
                    padding_inline: (prop == 1).then_some(step),
                    padding_block: (prop == 2).then_some(step),
                    padding_inline_start: (prop == 3).then_some(step),
                    padding_inline_end: (prop == 4).then_some(step),
                    padding_block_start: (prop == 5).then_some(step),
                    padding_block_end: (prop == 6).then_some(step),
                }
            });
            let (viewport, content) = html.split_once('>').unwrap();
            assert!(!viewport.contains("--container-padding-"));
            for (edge_index, edge) in edges.iter().enumerate() {
                let is_affected = prop == 0
                    || (prop == 1 && edge_index < 2)
                    || (prop == 2 && edge_index >= 2)
                    || prop == edge_index + 3;
                let expected_token = if is_affected { token } else { "0" };
                let declaration =
                    format!("--container-padding-{edge}:var(--spacing-{expected_token});");
                assert!(
                    content.contains(&declaration),
                    "prop {prop}, {token}: {html}"
                );
            }
        }
    }
}

#[test]
fn explicit_zero_edges_override_axes_and_axes_override_uniform_padding() {
    let html = render_element(rsx! {
        ScrollableArea {
            label: "Precedence",
            padding: SpacingStep::Ten,
            padding_inline: SpacingStep::Eight,
            padding_block: SpacingStep::Six,
            padding_inline_start: SpacingStep::Zero,
            padding_block_end: SpacingStep::Zero,
        }
    });
    for (edge, token) in [
        ("inline-start", "0"),
        ("inline-end", "8"),
        ("block-start", "6"),
        ("block-end", "0"),
    ] {
        assert!(html.contains(&format!(
            "--container-padding-{edge}:var(--spacing-{token});"
        )));
    }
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
