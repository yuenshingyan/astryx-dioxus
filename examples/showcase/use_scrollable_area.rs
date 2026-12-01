use astryx_dioxus::{
    ScrollAxis, ScrollKeyboardAccess, ScrollableAreaRole, UseScrollableAreaOptions,
    use_scrollable_area,
};
use dioxus::html::onmounted as mounted_attribute;
use dioxus::prelude::*;

#[component]
pub fn UseScrollableAreaExamples() -> Element {
    let mut has_input = use_signal(|| false);
    rsx! {
        section { id: "use-scrollable-area-examples",
            h2 { "useScrollableArea" }
            ScrollSample {
                id: "activity-history",
                title: "Activity history",
                keyboard_access: ScrollKeyboardAccess::Viewport {
                    label: "Activity history".into(), role: Some(ScrollableAreaRole::Region),
                },
                p { "Activity from the last week" }
            }
            button { id: "scroll-hook-toggle-first", r#type: "button", onclick: move |_| has_input.toggle(),
                "Switch first control between a link and an input"
            }
            ScrollSample {
                id: "recent-reports",
                title: "Recent reports: automatic keyboard entry",
                keyboard_access: ScrollKeyboardAccess::ContentOrViewport {
                    label: "Recent reports".into(), role: None,
                },
                if has_input() {
                    input { aria_label: "Filter reports" }
                } else {
                    a { href: "#recent-reports", "Open the latest report" }
                }
            }
            ScrollSample {
                id: "document-log",
                title: "Document log: content provides keyboard entry",
                keyboard_access: ScrollKeyboardAccess::Content,
                // This ordinary link gives the browser's native scroll keys access to the full range.
                a { href: "#document-log", "Open the latest document" }
            }
        }
    }
}

#[component]
fn ScrollSample(
    id: &'static str,
    title: &'static str,
    keyboard_access: ScrollKeyboardAccess,
    children: Element,
) -> Element {
    let mut viewport_mounted = use_signal(|| false);
    let mut content_mounted = use_signal(|| false);
    let area = use_scrollable_area(UseScrollableAreaOptions::new(
        ScrollAxis::Block,
        keyboard_access,
    ));
    let block = area.state().block;
    let block_status = if !block.is_scrollable {
        "Fitting"
    } else if block.at_start {
        "At start"
    } else if block.at_end {
        "At end"
    } else {
        "Between edges"
    };
    let viewport = area.get_viewport_props(vec![
        Attribute::new("id", id, None, false),
        Attribute::new("class", "scroll-hook-demo-viewport", None, false),
        Attribute::new(
            "style",
            "max-block-size: 9rem; border: 1px solid currentColor",
            None,
            false,
        ),
        mounted_attribute(move |_| viewport_mounted.set(true)),
    ]);
    let content = area.get_content_props(vec![
        Attribute::new("class", "scroll-hook-demo-content", None, false),
        Attribute::new(
            "style",
            "display: grid; gap: 0.5rem; padding: 0.5rem",
            None,
            false,
        ),
        mounted_attribute(move |_| content_mounted.set(true)),
    ]);
    let refs_mounted = if viewport_mounted() && content_mounted() {
        "true"
    } else {
        "false"
    };
    rsx! {
        h3 { "{title}" }
        div { ..viewport,
            div { ..content,
                {children}
                for entry in 1..=10 {
                    span { "Log entry {entry}" }
                }
            }
        }
        output { "data-scroll-example": id, "data-refs-mounted": refs_mounted, "{block_status}" }
    }
}
