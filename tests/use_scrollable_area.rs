use std::cell::RefCell;
use std::rc::Rc;

use astryx_dioxus::{
    ScrollAxis, ScrollKeyboardAccess, ScrollOverscroll, ScrollableAreaState,
    ScrollableAreaStickyContainment, UseScrollableAreaOptions, use_scrollable_area,
};
use dioxus::core::{AttributeValue, Mutation};
use dioxus::html::PlatformEventData;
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
fn resolved_getters_preserve_props_handlers_and_compose_each_ref_once() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        |calls: Rc<RefCell<Vec<&'static str>>>| {
            let area = use_scrollable_area(UseScrollableAreaOptions::new(
                ScrollAxis::Block,
                ScrollKeyboardAccess::Viewport {
                    label: "Resolved owner".into(),
                    role: None,
                },
            ));
            let props = |kind: &'static str| {
                let refs = calls.clone();
                let clicks = calls.clone();
                vec![
                    Attribute::new("class", format!("resolved-{kind}"), None, false),
                    Attribute::new("title", format!("Caller {kind}"), None, false),
                    Attribute::new("aria-describedby", "caller-description", None, false),
                    Attribute::new("data-caller", kind, None, false),
                    Attribute::new(
                        "style",
                        "display:grid;--caller:'a;b';overflow:hidden !important",
                        None,
                        false,
                    ),
                    Attribute::new(
                        "onmounted",
                        AttributeValue::listener(move |_: Event<PlatformEventData>| {
                            refs.borrow_mut().push(kind);
                        }),
                        None,
                        false,
                    ),
                    Attribute::new(
                        "onclick",
                        AttributeValue::listener(move |_: Event<PlatformEventData>| {
                            clicks.borrow_mut().push("click");
                        }),
                        None,
                        false,
                    ),
                ]
            };
            let mut viewport_props = props("viewport");
            for name in [
                "overflow",
                "overflow-x",
                "overflow-y",
                "overflow-inline",
                "overflow-block",
                "overscroll-behavior",
                "overscroll-behavior-x",
                "overscroll-behavior-y",
                "overscroll-behavior-inline",
                "overscroll-behavior-block",
            ] {
                viewport_props.push(Attribute::new(name, "hidden", Some("style"), false));
            }
            viewport_props.push(Attribute::new(
                "data-astryx-scroll-viewport",
                "spoof",
                None,
                false,
            ));
            let viewport = area.get_viewport_props(viewport_props);
            assert!(!viewport.iter().any(|attr| attr.namespace == Some("style")));
            let mut content_props = props("content");
            content_props.push(Attribute::new("data-scroll-content", "spoof", None, false));
            let content = area.get_content_props(content_props);
            for attrs in [&viewport, &content] {
                assert_eq!(
                    attrs.iter().filter(|attr| attr.name == "onmounted").count(),
                    1
                );
                assert_eq!(
                    attrs.iter().filter(|attr| attr.name == "onclick").count(),
                    1
                );
            }
            rsx! { section { ..viewport, div { ..content, "Real content box" } } }
        },
        calls.clone(),
    );
    let mutations = dom.rebuild_to_vec();
    let html = render(&dom);
    for kind in ["viewport", "content"] {
        assert_eq!(
            html.matches(&format!("class=\"resolved-{kind}\"")).count(),
            1
        );
        assert_eq!(html.matches(&format!("title=\"Caller {kind}\"")).count(), 1);
        assert_eq!(html.matches(&format!("data-caller=\"{kind}\"")).count(), 1);
    }
    assert_eq!(
        html.matches("aria-describedby=\"caller-description\"")
            .count(),
        2
    );
    assert_eq!(html.matches("display:grid").count(), 2);
    assert_eq!(html.matches("data-astryx-scroll-viewport=").count(), 1);
    assert_eq!(html.matches("data-scroll-content=").count(), 1);
    assert!(!html.contains("spoof"));
    let mut mounted_count = 0;
    let mut click_count = 0;
    for mutation in mutations.edits {
        if let Mutation::NewEventListener { name, id } = mutation
            && (name == "mounted" || name == "click")
        {
            let event = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), false);
            dom.runtime().handle_event(&name, event.into_any(), id);
            if name == "mounted" {
                mounted_count += 1;
            } else {
                click_count += 1;
            }
        }
    }
    assert_eq!(mounted_count, 2);
    assert_eq!(click_count, 2);
    let calls = calls.borrow();
    assert_eq!(calls.iter().filter(|&&name| name == "viewport").count(), 1);
    assert_eq!(calls.iter().filter(|&&name| name == "content").count(), 1);
    assert_eq!(calls.iter().filter(|&&name| name == "click").count(), 2);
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
