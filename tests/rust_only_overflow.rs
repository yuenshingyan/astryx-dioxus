use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    OverflowCollapseFrom, OverflowListProps, OverflowListWithNotifications, SpacingStep,
    UseOverflowBehavior, UseOverflowOptions, use_overflow, use_scroll_overflow,
};

#[path = "../src/hooks/use_scroll_overflow/edges.rs"]
mod edges;

use edges::scroll_edges;

#[test]
fn rtl_and_ltr_use_the_same_fractional_logical_tolerance() {
    for (is_rtl, sign) in [(false, 1.0), (true, -1.0)] {
        let measure = |range, offset| scroll_edges(range, sign * offset, is_rtl);
        assert_eq!(measure(1.0, 0.0), [false, false, false]);
        assert_eq!(measure(2.0, 1.0), [false, false, true]);
        assert_eq!(measure(10.0, 1.0), [false, true, true]);
        assert_eq!(measure(10.0, 1.125), [true, true, true]);
        assert_eq!(measure(10.0, 8.875), [true, true, true]);
        assert_eq!(measure(10.0, 9.0), [true, false, true]);
        assert_eq!(measure(10.0, -4.0), [false, true, true]);
        assert_eq!(measure(10.0, 14.0), [true, false, true]);
    }
}

#[test]
fn overflow_list_applies_its_initial_cap_without_browser_measurement() {
    fn app() -> Element {
        let list = OverflowListProps {
            items: vec![
                rsx!(span { "Alpha" }),
                rsx!(span { "Beta" }),
                rsx!(span { "Gamma" }),
            ],
            gap: SpacingStep::Two,
            min_visible_items: 0,
            max_visible_items: Some(1),
            collapse_from: OverflowCollapseFrom::Start,
            overflow_renderer: None,
        };
        rsx! {
            OverflowListWithNotifications {
                list,
                on_overflow_change: |_| -> () { panic!("SSR must not publish a browser measurement") },
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (measure, visible) = html.split_once("astryx-overflow-list__row").unwrap();
    for label in ["Alpha", "Beta", "Gamma"] {
        assert!(measure.contains(label), "{html}");
    }
    assert!(visible.contains("Gamma"), "{html}");
    assert!(
        !visible.contains("Alpha") && !visible.contains("Beta"),
        "{html}"
    );
}

#[test]
fn parent_observation_does_not_change_the_standalone_hooks_hydration_state() {
    fn app() -> Element {
        let overflow = use_overflow(
            2,
            UseOverflowOptions {
                behavior: UseOverflowBehavior::ObserveParent,
                collapse_from: OverflowCollapseFrom::Start,
                min_visible_items: 9,
                gap: 2.5,
            },
        );
        let scroll = use_scroll_overflow();
        assert_eq!(overflow.visible_count, 2);
        assert!(!overflow.has_overflow);
        assert!(!scroll.has_overflow && !scroll.overflow_start && !scroll.overflow_end);
        rsx! {
            section { onmounted: scroll.scroll_ref,
                div { onmounted: overflow.container_ref, "Visible" }
                div { onmounted: overflow.measure_ref, inert: true, "Measured" }
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(
        html,
        "<section><div>Visible</div><div inert=true>Measured</div></section>"
    );
}
