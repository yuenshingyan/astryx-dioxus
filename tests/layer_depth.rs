use astryx_dioxus::{Dialog, LayerDepthProvider};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[test]
fn depth_boundaries_add_no_dom_or_accessible_names() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            LayerDepthProvider {
                p { "Before" }
                LayerDepthProvider { button { "Action" } }
                p { "After" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("<p>Before</p>"), "{html}");
    assert!(html.contains("<button>Action</button>"), "{html}");
    assert!(html.contains("<p>After</p>"), "{html}");
    assert!(!html.contains("<div"), "{html}");
    assert!(!html.contains("aria-"), "{html}");
}

#[test]
fn nested_dialog_depth_keeps_native_and_inline_semantics_caller_owned() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { is_open: false, on_open_change: |_| {}, label: "Outer",
                Dialog { is_open: false, on_open_change: |_| {}, label: "Inner", "Nested" }
            }
            Dialog { is_open: true, is_inline: true, on_open_change: |_| {}, label: "Inline", "Preview" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("<dialog ").count(), 2, "{html}");
    assert_eq!(html.matches("data-open=\"false\"").count(), 2, "{html}");
    assert!(!html.contains("aria-modal"), "{html}");
    assert!(html.contains("aria-label=\"Outer\""), "{html}");
    assert!(html.contains("aria-label=\"Inner\""), "{html}");
    assert!(html.contains("aria-label=\"Inline\""), "{html}");
}
