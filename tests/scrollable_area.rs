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
        "aria-label=\"Recently opened files\"",
        "data-scroll-axis=\"inline\"",
    ] {
        assert!(viewport.contains(expected), "{viewport}");
    }
    assert!(!viewport.contains("--container-padding-"), "{viewport}");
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
fn catalog_arrangements_render_panel_content_and_named_viewports() {
    let html = render_element(rsx! { ScrollableAreaExamples {} });
    let mut rest = html.as_str();
    for (title, viewport, axis, label, cards, viewports, sticky, detail) in [
        (
            "Sticky Section Labels",
            "sticky",
            "block",
            "Workspace files",
            12,
            1,
            3,
            "12 files across 3 sections",
        ),
        (
            "Sticky Passthrough",
            "passthrough",
            "block",
            "Workspace files",
            18,
            3,
            3,
            "18 files across 3 sections",
        ),
        (
            "Overscroll",
            "overscroll",
            "block",
            "Workspace files",
            12,
            3,
            0,
            "Two sections, two edge policies",
        ),
        (
            "Two-Axis Board",
            "board",
            "both",
            "Workspace board",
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
            format!("aria-label=\"{label}\""),
            format!("data-scroll-axis=\"{axis}\""),
            "role=\"region\"".to_owned(),
            "height:300px".to_owned(),
        ] {
            assert!(root.contains(&attribute), "{title}: {root}");
        }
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
fn native_viewport_owns_semantics_and_content_publishes_padding() {
    let html = render_element(rsx! { ScrollableArea {
        id: "viewport", label: "Files", role: ScrollableAreaRole::Region, axis: ScrollAxis::Both,
        height: SizeValue::from(200), padding: SpacingStep::Two, padding_inline: SpacingStep::Four,
        padding_inline_end: SpacingStep::Zero,
        "aria-label": "Ignored", tabindex: "5", "Files go here"
    } });
    for expected in [
        "role=\"region\"",
        "aria-label=\"Files\"",
        "data-axis=\"both\"",
        "height:200px",
        "id=\"viewport\"",
        "data-scroll-content",
        "--container-padding-inline-start:var(--spacing-4)",
        "--container-padding-inline-end:var(--spacing-0)",
        "--container-padding-block-start:var(--spacing-2)",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert_eq!(html.matches("<div").count(), 2);
    assert!(!html.contains("Ignored") && !html.contains("tabindex"));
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
