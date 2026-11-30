use astryx_dioxus::{
    ScrollAxis, ScrollKeyboardAccess, ScrollOverscroll, ScrollableAreaState,
    ScrollableAreaStickyContainment, UseScrollableAreaOptions, use_scrollable_area,
};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/use_scrollable_area.rs"]
mod showcase;

use showcase::UseScrollableAreaExamples;

#[test]
fn named_viewport_owns_semantics_but_is_not_a_tab_stop_before_measurement() {
    fn app() -> Element {
        let options = UseScrollableAreaOptions::new(
            ScrollAxis::Both,
            ScrollKeyboardAccess::Viewport {
                label: " Activity history ".into(),
                role: None,
            },
        );
        assert!(options.overscroll == ScrollOverscroll::Allow);
        assert!(options.sticky_containment == ScrollableAreaStickyContainment::WhenScrollable);
        let area = use_scrollable_area(options);
        assert_eq!(area.state(), ScrollableAreaState::default());
        let viewport = area.get_viewport_props(vec![
            Attribute::new("role", "alert", None, false),
            Attribute::new("aria-label", "Ignored name", None, false),
            Attribute::new("aria-labelledby", "ignored", None, false),
            Attribute::new("tabindex", 7, None, false),
            Attribute::new("class", "resolved-viewport", None, false),
            Attribute::new("overflow-inline", "auto", Some("style"), false),
        ]);
        let content = area.get_content_props(vec![
            Attribute::new("class", "resolved-content", None, false),
            Attribute::new("style", "display:grid", None, false),
        ]);
        rsx! { section { ..viewport, div { ..content, "Events" } } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("role=\"group\""));
    assert!(html.contains("aria-label=\"Activity history\""));
    assert!(html.contains("data-scroll-axis=\"both\""));
    for edge in ["inline-start", "inline-end", "block-start", "block-end"] {
        assert!(html.contains(&format!("data-scroll-{edge}=\"true\"")));
    }
    for attr in [
        "aria-labelledby",
        "Ignored name",
        "tabindex",
        "data-scrollable-",
        "overflow-inline",
    ] {
        assert!(!html.contains(attr), "unexpected {attr}: {html}");
    }
    assert!(html.contains("class=\"resolved-viewport\""));
    assert!(html.contains("class=\"resolved-content\""));
    assert!(html.contains("style=\"display:grid\""));
}

#[test]
fn content_owner_preserves_integration_attributes() {
    fn app() -> Element {
        let area = use_scrollable_area(UseScrollableAreaOptions::new(
            ScrollAxis::Inline,
            ScrollKeyboardAccess::Content,
        ));
        let viewport = area.get_viewport_props(vec![
            Attribute::new("role", "list", None, false),
            Attribute::new("aria-labelledby", "caller-name", None, false),
            Attribute::new("tabindex", -1, None, false),
        ]);
        rsx! { div { ..viewport, div { ..area.get_content_props(vec![]), "Caller entry" } } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-scroll-axis=\"inline\""));
    assert!(html.contains("role=\"list\""));
    assert!(html.contains("aria-labelledby=\"caller-name\""));
    // SSR can render integer attributes without quotes; the HTML value is the same.
    let viewport = html.split_once('>').expect("viewport opening tag").0;
    assert!(
        viewport
            .split_ascii_whitespace()
            .any(|attr| matches!(attr, "tabindex=-1" | "tabindex=\"-1\"")),
        "expected the caller's tabindex on the viewport: {viewport}"
    );
}

#[test]
fn showcase_renders_three_keyboard_owners_and_their_real_content_boxes() {
    let mut dom = VirtualDom::new(UseScrollableAreaExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"activity-history\""));
    assert!(html.contains("aria-label=\"Activity history\""));
    assert!(html.contains("role=\"region\""));
    assert!(html.contains("aria-label=\"Recent reports\""));
    assert!(html.contains("role=\"group\""));
    assert!(html.contains("href=\"#document-log\""));
    assert_eq!(html.matches("data-scroll-content=").count(), 3);
    assert_eq!(html.matches("Fitting").count(), 3);
}
