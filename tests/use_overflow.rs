use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    OverflowCollapseFrom, UseOverflow, UseOverflowBehavior, UseOverflowOptions, use_overflow,
};

#[path = "../examples/showcase/use_overflow.rs"]
mod showcase;

use showcase::UseOverflowExamples;

#[test]
fn mounted_fixture_starts_with_all_items_during_ssr() {
    let mut dom = VirtualDom::new(UseOverflowExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("id=\"rust-overflow-count\">3</output>"),
        "{html}"
    );
    assert!(html.contains("id=\"rust-overflow-visible\""), "{html}");
    assert!(html.contains("id=\"rust-overflow-measure\""), "{html}");
}

#[test]
fn required_item_count_and_documented_defaults() {
    let _: fn(usize, UseOverflowOptions) -> UseOverflow = use_overflow;
    let options = UseOverflowOptions::default();
    assert_eq!(options.gap, 0.0);
    assert_eq!(options.min_visible_items, 0);
    assert_eq!(options.collapse_from, OverflowCollapseFrom::End);
    assert_eq!(options.behavior, UseOverflowBehavior::ObserveSelf);
}

#[test]
fn unmounted_hook_keeps_all_items_in_caller_owned_markup() {
    fn app() -> Element {
        let items = ["Alpha", "Beta", "Gamma"];
        let overflow = use_overflow(items.len(), UseOverflowOptions::default());
        let empty = use_overflow(0, UseOverflowOptions::default());
        assert_eq!(overflow.visible_count, items.len());
        assert!(!overflow.has_overflow);
        assert_eq!(empty.visible_count, 0);
        assert!(!empty.has_overflow);
        rsx! {
            div { id: "visible", onmounted: overflow.container_ref,
                for label in &items[..overflow.visible_count] {
                    button { "{label}" }
                }
                if overflow.has_overflow {
                    button { "+{items.len() - overflow.visible_count} more" }
                }
            }
            div { id: "measure", inert: true, "aria-hidden": "true",
                style: "position:absolute;visibility:hidden", onmounted: overflow.measure_ref,
                for label in items {
                    button { "{label}" }
                }
                button { "data-overflow-indicator": "", "+3 more" }
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (visible, measure) = html.split_once("id=\"measure\"").unwrap();
    let items = "<button>Alpha</button><button>Beta</button><button>Gamma</button>";
    assert!(visible.contains(items), "{html}");
    assert!(!visible.contains("more"), "{html}");
    for expected in [
        "inert",
        "aria-hidden=\"true\"",
        "position:absolute;visibility:hidden",
        items,
    ] {
        assert!(measure.contains(expected), "missing {expected}: {html}");
    }
    let (measured_items, indicator) = measure
        .split_once("<button data-overflow-indicator=\"\">")
        .unwrap();
    assert!(measured_items.ends_with(items), "{html}");
    assert_eq!(indicator, "+3 more</button></div>");
}
