use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    STYLES, ScrollAxis, ScrollableArea, ScrollableAreaRole, SizeValue, SpacingStep,
};

use self::showcase::ScrollableAreaExamples;

#[path = "../examples/showcase/scrollable_area.rs"]
mod showcase;

#[test]
fn inline_rail_showcase_separates_viewport_bleed_from_content_insets() {
    let html = render_element(rsx! { ScrollableAreaExamples {} });
    let (_, rail) = html.split_once("id=\"scroll-area-rail-card\"").unwrap();
    let (rail, _) = rail.split_once("Sticky group headers").unwrap();
    let (header, rest) = rail
        .split_once("astryx-scrollable-area--full-bleed")
        .unwrap();
    assert!(header.contains("id=\"scroll-area-rail-heading\""));
    assert!(header.contains("href=\"#scroll-area-block\""));
    let (viewport, content) = rest.split_once('>').unwrap();
    for expected in [
        "id=\"scroll-area-inline\"",
        "role=\"region\"",
        "data-scroll-axis=\"inline\"",
    ] {
        assert!(viewport.contains(expected), "{viewport}");
    }
    assert!(!viewport.contains("--container-padding-"), "{viewport}");
    assert!(!viewport.contains("aria-label"), "{viewport}");
    let (content_root, cards) = content.split_once('>').unwrap();
    for expected in [
        "data-scroll-content",
        "--container-padding-inline-start:var(--spacing-4);",
        "--container-padding-inline-end:var(--spacing-4);",
        "--container-padding-block-start:var(--spacing-0-5);",
        "--container-padding-block-end:var(--spacing-4);",
    ] {
        assert!(content_root.contains(expected), "{content_root}");
    }
    assert_eq!(cards.matches("data-variant=\"muted\"").count(), 7);
    assert!(cards.contains("Q3 launch brief") && cards.contains("Partner deck"));
}

#[test]
fn file_panel_showcase_keeps_heading_and_three_file_grids_inside_fixed_viewport() {
    let html = render_element(rsx! { ScrollableAreaExamples {} });
    let (_, panel) = html.split_once("astryx-scrollable-area ").unwrap();
    let (root, content) = panel.split_once('>').unwrap();
    assert!(root.contains("id=\"scroll-area-block\""), "{root}");
    assert!(root.contains("height:300px"), "{root}");
    assert!(root.contains("role=\"region\""), "{root}");
    let (content, _) = content
        .split_once("ScrollableArea — Inline Rail</h3>")
        .unwrap();
    assert_eq!(content.matches("data-scroll-content").count(), 1);
    assert_eq!(content.matches("data-variant=\"muted\"").count(), 12);
    assert_eq!(content.matches("astryx-grid ").count(), 3);
    assert!(content.contains("Workspace files</h3>"));
    assert!(content.contains("12 files across 3 sections"));
    for label in ["Recently opened", "Shared with you", "Archived"] {
        assert!(content.contains(label), "{label}");
    }
    assert!(!content.contains("position:sticky"));
    for edge in ["inline-start", "inline-end", "block-start", "block-end"] {
        assert!(content.contains(&format!("--container-padding-{edge}:var(--spacing-4);")));
    }
}

#[test]
fn catalog_arrangements_render_panel_content_and_named_viewports() {
    let html = render_element(rsx! { ScrollableAreaExamples {} });
    let mut rest = html.as_str();
    for (title, viewport, axis, cards, viewports, sticky, detail) in [
        (
            "Sticky Section Labels",
            "sticky",
            "block",
            12,
            1,
            3,
            "12 files across 3 sections",
        ),
        (
            "Sticky Passthrough",
            "passthrough",
            "block",
            18,
            3,
            3,
            "18 files across 3 sections",
        ),
        (
            "Overscroll",
            "overscroll",
            "block",
            12,
            3,
            0,
            "Two sections, two edge policies",
        ),
        (
            "Two-Axis Board",
            "board",
            "both",
            16,
            1,
            0,
            "16 files across 4 sections",
        ),
    ] {
        rest = rest
            .split_once(&format!("ScrollableArea — {title}</h3>"))
            .unwrap()
            .1;
        let panel = rest.split("<h3>ScrollableArea — ").next().unwrap();
        let (_, viewport_tree) = panel.split_once("astryx-scrollable-area ").unwrap();
        let (root, content) = viewport_tree.split_once('>').unwrap();
        for attribute in [
            format!("id=\"scroll-area-catalog-{viewport}\""),
            format!("data-scroll-axis=\"{axis}\""),
            "role=\"region\"".to_owned(),
            "height:300px".to_owned(),
        ] {
            assert!(root.contains(&attribute), "{title}: {root}");
        }
        assert!(!root.contains("aria-label"), "{title}: {root}");
        assert!(content.contains(detail), "{title}");
        assert_eq!(
            content.matches("data-variant=\"muted\"").count(),
            cards,
            "{title}"
        );
        assert_eq!(
            content.matches("data-scroll-content").count(),
            viewports,
            "{title}"
        );
        assert_eq!(
            content
                .matches("position:sticky;inset-block-start:0")
                .count(),
            sticky,
            "{title}"
        );
        if viewport == "overscroll" {
            assert_eq!(content.matches("height:150px").count(), 2);
            assert!(content.contains("the panel keeps going"));
            assert!(content.contains("the panel stays where it is"));
        }
    }
}

#[test]
fn two_axis_board_keeps_four_fixed_columns_and_heading_in_one_content_box() {
    let html = render_element(rsx! { ScrollableAreaExamples {} });
    let (_, board) = html
        .split_once("ScrollableArea — Two-Axis Board</h3>")
        .unwrap();
    let (_, viewport) = board.split_once("astryx-scrollable-area ").unwrap();
    let (root, content) = viewport.split_once('>').unwrap();
    assert!(root.contains("id=\"scroll-area-catalog-board\""));
    assert!(root.contains("data-scroll-axis=\"both\""));
    assert!(root.contains("height:300px"));
    assert_eq!(content.matches("data-scroll-content").count(), 1);
    assert_eq!(content.matches("data-astryx-scroll-viewport").count(), 0);
    assert_eq!(content.matches("width:180px").count(), 4);
    assert_eq!(content.matches("data-variant=\"muted\"").count(), 16);
    assert!(content.contains("Workspace board</h3>"));
    for label in [
        "Recently opened",
        "Shared with you",
        "Templates",
        "Archived",
    ] {
        assert!(content.contains(label), "{label}");
    }
}

#[test]
fn native_viewport_owns_semantics_and_content_publishes_padding() {
    let html = render_element(rsx! { ScrollableArea {
        id: "viewport", label: "Files", role: ScrollableAreaRole::Region, axis: ScrollAxis::Both,
        width: SizeValue::from("calc(100% - 2rem)"), height: SizeValue::from(200),
        max_width: SizeValue::from("min(90vw, 42rem)"), min_height: SizeValue::from("var(--panel-min-height)"),
        padding: SpacingStep::Two, padding_inline: SpacingStep::Four, padding_inline_end: SpacingStep::Zero,
        padding_block: SpacingStep::Three, padding_block_start: SpacingStep::OneAndHalf,
        "aria-label": "Ignored", tabindex: "5", "Files go here"
    } });
    let (viewport, content) = html.split_once('>').unwrap();
    for expected in [
        "role=\"region\"",
        "data-axis=\"both\"",
        "width:calc(100% - 2rem);",
        "height:200px;",
        "max-width:min(90vw, 42rem);",
        "min-height:var(--panel-min-height);",
        "id=\"viewport\"",
    ] {
        assert!(viewport.contains(expected), "{viewport}");
    }
    for expected in [
        "data-scroll-content",
        "--container-padding-inline-start:var(--spacing-4);",
        "--container-padding-inline-end:var(--spacing-0);",
        "--container-padding-block-start:var(--spacing-1-5);",
        "--container-padding-block-end:var(--spacing-3);",
        "Files go here",
    ] {
        assert!(content.contains(expected), "{content}");
    }
    assert_eq!(html.matches("<div").count(), 2);
    assert!(!viewport.contains("aria-label") && !viewport.contains("tabindex"));
    assert!(!viewport.contains("--container-padding-"));
}

#[test]
fn defaults_render_a_block_group_with_zero_insets_and_no_bleed() {
    let html = render_element(rsx! { ScrollableArea { label: "Files" } });
    let (viewport, content) = html.split_once('>').unwrap();
    assert!(viewport.contains("role=\"group\""));
    assert!(viewport.contains("data-scroll-axis=\"block\""));
    assert!(!viewport.contains("full-bleed"));
    assert!(!viewport.contains("aria-label") && !viewport.contains("tabindex"));
    for edge in ["inline-start", "inline-end", "block-start", "block-end"] {
        assert!(content.contains(&format!("--container-padding-{edge}:var(--spacing-0);")));
    }
}

#[test]
fn bundled_viewport_styles_gate_scroll_state_on_support() {
    let styles = STYLES.split_whitespace().collect::<Vec<_>>().join(" ");
    let (_, viewport_styles) = styles
        .split_once(".astryx-scrollable-area {")
        .expect("bundled viewport styles");
    let (base, _) = viewport_styles.split_once('}').expect("viewport rule end");
    assert!(!base.contains("container-type"), "{base}");
    assert!(styles.contains(
        "@supports (container-type: scroll-state) { .astryx-scrollable-area { container-type: scroll-state; } }"
    ));
}
