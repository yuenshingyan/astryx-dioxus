use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Layout, LayoutPanel};

#[test]
fn side_slot_dividers_are_explicit_and_independent_of_layout_defaults() {
    for default_has_dividers in [false, true] {
        for has_divider in [false, true] {
            let html = render_element(rsx! {
                Layout { default_has_dividers,
                    start: rsx! { LayoutPanel { has_divider, "Start" } },
                    end: rsx! { LayoutPanel { has_divider, "End" } },
                }
            });
            assert_eq!(
                html.matches("astryx-layout-panel--start").count(),
                1,
                "{html}"
            );
            assert_eq!(
                html.matches("astryx-layout-panel--end").count(),
                1,
                "{html}"
            );
            assert_eq!(
                html.matches("astryx-layout-panel--divider").count(),
                if has_divider { 2 } else { 0 },
                "{html}"
            );
            assert_eq!(
                html.matches("astryx-layout-panel--collapse-gap").count(),
                if has_divider { 0 } else { 2 },
                "{html}"
            );
        }
        let html = render_element(rsx! {
            Layout { default_has_dividers,
                start: rsx! { LayoutPanel { "Start" } },
                end: rsx! { LayoutPanel { "End" } },
            }
        });
        assert!(!html.contains("astryx-layout-panel--divider"), "{html}");
        assert_eq!(
            html.matches("astryx-layout-panel--collapse-gap").count(),
            2,
            "{html}"
        );
    }
}

#[test]
fn disabled_scrolling_does_not_measure_or_discard_optional_semantics() {
    for has_role in [false, true] {
        for has_label in [false, true] {
            let html = render_element(rsx! {
                LayoutPanel {
                    is_scrollable: false,
                    role: has_role.then_some("complementary"),
                    label: has_label.then(|| "Details".to_owned()),
                    "Panel body"
                }
            });
            assert!(!html.contains("astryx-layout-panel--scrollable"), "{html}");
            assert!(!html.contains("data-astryx-panel-scroll"), "{html}");
            assert_eq!(html.contains("role=\"complementary\""), has_role, "{html}");
            assert_eq!(html.contains("aria-label=\"Details\""), has_label, "{html}");
            assert!(!html.contains("role=\"group\""), "{html}");
            assert!(html.contains("Panel body"), "{html}");
        }
    }
}
