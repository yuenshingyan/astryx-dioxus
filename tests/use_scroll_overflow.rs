use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::use_scroll_overflow;

#[path = "../examples/showcase/use_scroll_overflow.rs"]
mod showcase;

use showcase::UseScrollOverflowExamples;

#[test]
fn no_argument_hook_is_inert_during_ssr() {
    fn app() -> Element {
        let overflow = use_scroll_overflow();
        assert!(!overflow.overflow_start && !overflow.overflow_end && !overflow.has_overflow);
        rsx! {
            div { onmounted: overflow.scroll_ref, style: "overflow-x:scroll", "Caller content" }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(
        html,
        r#"<div style="overflow-x:scroll">Caller content</div>"#
    );
}

#[test]
fn filter_strip_example_starts_fitting_with_named_controls() {
    let mut dom = VirtualDom::new(UseScrollOverflowExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "useScrollOverflow — Filter Strip Edge Fades",
        "aria-label=\"Active filters\"",
        "aria-label=\"Remove Open now\"",
        "aria-label=\"Remove Free delivery\"",
        "Add filter",
        "Right to left",
        "mask-image:none",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("Previous filters"), "{html}");
    assert!(!html.contains("Next filters"), "{html}");
}
