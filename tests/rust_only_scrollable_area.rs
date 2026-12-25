use astryx_dioxus::{
    LayoutContent, ScrollAxis, ScrollKeyboardAccess, ScrollableAreaState, StackItem, StackItemRoot,
    UseScrollableAreaOptions, use_scrollable_area,
};
use dioxus::prelude::*;
use dioxus_ssr::render;

fn attr_values<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
    let prefix = format!(" {name}=\"");
    html.split(prefix.as_str())
        .skip(1)
        .filter_map(|value| value.split_once('"').map(|(value, _)| value))
        .collect()
}

#[test]
fn standalone_owners_pair_their_own_boxes_without_sharing_initial_state() {
    fn app() -> Element {
        let first = use_scrollable_area(UseScrollableAreaOptions::new(
            ScrollAxis::Inline,
            ScrollKeyboardAccess::Content,
        ));
        let second = use_scrollable_area(UseScrollableAreaOptions::new(
            ScrollAxis::Block,
            ScrollKeyboardAccess::ContentOrViewport {
                label: "Second list".into(),
                role: None,
            },
        ));
        assert_eq!(first.state(), ScrollableAreaState::default());
        assert_eq!(second.state(), ScrollableAreaState::default());
        rsx! {
            section { ..first.get_viewport_props(vec![]),
                div { ..first.get_content_props(vec![]), "First" }
            }
            section { ..second.get_viewport_props(vec![]),
                div { ..second.get_content_props(vec![]), "Second" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    let viewports = attr_values(&html, "data-astryx-scroll-viewport");
    assert_eq!(viewports.len(), 2);
    assert_ne!(viewports[0], viewports[1]);
    assert_eq!(viewports, attr_values(&html, "data-scroll-content"));
    assert_eq!(attr_values(&html, "data-scroll-axis"), ["inline", "block"]);
    assert_eq!(attr_values(&html, "aria-label"), ["Second list"]);
    assert!(!html.contains("tabindex="));
}

#[test]
fn scroll_regions_defer_automatic_names_but_leave_explicit_semantics_intact() {
    fn app() -> Element {
        rsx! {
            LayoutContent { is_scrollable: true, scroll_label: "Automatic name",
                "Measure this region"
            }
            StackItem {
                root: StackItemRoot::Span,
                is_scrollable: true,
                role: "note",
                aria_label: "Caller note",
                "Do not measure this region"
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(attr_values(&html, "data-astryx-content-scroll").len(), 1);
    assert!(!html.contains("data-astryx-item-scroll"));
    assert!(!html.contains("Automatic name"));
    assert!(html.contains("<span"));
    assert_eq!(attr_values(&html, "role"), ["note"]);
    assert_eq!(attr_values(&html, "aria-label"), ["Caller note"]);
}
