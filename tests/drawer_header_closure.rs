use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[path = "../examples/showcase/drawer_header.rs"]
mod drawer_header_examples;

use drawer_header_examples::DrawerHeaderExamples;

#[test]
fn structured_showcase_renders_title_subtitle_close_and_body_without_an_overlay() {
    let html = render_element(rsx! { DrawerHeaderExamples {} });
    let (preview, _) = html
        .split_once("<h3")
        .expect("first inline example heading");
    assert!(!preview.contains("<dialog"), "{preview}");
    assert!(preview.contains("width:360px;max-width:100%"), "{preview}");
    assert!(preview.contains("data-divider=\"true\""), "{preview}");
    let mut remaining = preview;
    for marker in [
        "id=\"drawer-header-preview\"",
        "astryx-drawer-header-title-block",
        ">Host details</h2>",
        ">web-prod-04</span>",
        "astryx-drawer-header-end-content",
        "aria-label=\"Close\"",
        "astryx-drawer-header-close-icon",
        "astryx-layout-content",
        "Drawer body content goes here.",
    ] {
        remaining = remaining
            .split_once(marker)
            .unwrap_or_else(|| panic!("missing or out of order {marker}: {preview}"))
            .1;
    }
    assert_eq!(preview.matches("<button ").count(), 1, "{preview}");
}

#[test]
fn inline_host_example_keeps_location_and_badge_without_a_close_action() {
    let html = render_element(rsx! { DrawerHeaderExamples {} });
    let (_, inline) = html
        .split_once("id=\"drawer-header-inline-host\"")
        .expect("inline host header");
    let (inline, _) = inline
        .split_once("id=\"drawer-header-host-trigger\"")
        .expect("next controlled example launcher");
    let mut remaining = inline;
    for marker in [
        ">web-prod-04</h2>",
        ">us-east-1</span>",
        "astryx-drawer-header-end-content",
        "astryx-badge",
        "Healthy",
    ] {
        remaining = remaining
            .split_once(marker)
            .unwrap_or_else(|| panic!("missing or out of order {marker}: {inline}"))
            .1;
    }
    // The next launcher's opening tag precedes its id, but its attributes
    // cannot introduce a header close glyph or an icon-only Close action.
    for forbidden in [
        "astryx-drawer-header-close-icon",
        "aria-label=\"Close\"",
        "data-icon-only=\"true\"",
        "data-compensation",
        "data-autofocus",
        "aria-labelledby",
    ] {
        assert!(
            !inline.contains(forbidden),
            "unexpected {forbidden}: {inline}"
        );
    }
}
