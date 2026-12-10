use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutPanel, SizeValue};

#[test]
fn content_width_composition_matrix_preserves_arithmetic_fallbacks() {
    for (width, can_align) in [
        ("517px", true),
        ("60ch", true),
        ("calc(var(--length))", true),
        ("50%", false),
        ("calc(100% - 240px)", false),
        ("min(400px, 60%)", false),
        ("max(240px, 60%)", false),
        ("clamp(240px, 60%, 400px)", false),
        ("fit-content", false),
        ("max-content", false),
        ("min-content", false),
        ("var(--length)", false),
    ] {
        for (has_start, has_end) in [(false, false), (true, false), (false, true), (true, true)] {
            let html = render_element(rsx! {
                Layout {
                    content_width: SizeValue::from(width),
                    header: rsx! { LayoutHeader { has_divider: true, "Header" } },
                    footer: rsx! { LayoutFooter { has_divider: true, "Footer" } },
                    start: rsx! { if has_start { LayoutPanel { "Start" } } },
                    end: rsx! { if has_end { LayoutPanel { "End" } } },
                    LayoutContent { "Body" }
                }
            });
            let should_align = can_align && !(has_start && has_end);
            assert!(
                html.contains(&format!("--layout-content-width:{width};")),
                "{html}"
            );
            assert_eq!(
                html.contains("astryx-layout__middle--align"),
                should_align,
                "{width}, start={has_start}, end={has_end}: {html}"
            );
            assert_eq!(
                html.contains("astryx-layout__middle--constrained"),
                !should_align,
                "{html}"
            );
            assert_eq!(
                html.contains("--layout-alignment-width:"),
                should_align,
                "{html}"
            );
            assert_eq!(html.matches("data-divider=\"true\"").count(), 2, "{html}");
        }
    }
}

#[test]
fn content_width_accepts_arbitrary_pixel_values_not_only_recommended_widths() {
    for width in [317, 517, 640, 813, 960, 1207] {
        let html = render_element(rsx! {
            Layout { content_width: SizeValue::from(width), LayoutContent { "Body" } }
        });
        assert!(
            html.contains(&format!("--layout-content-width:{width}px;")),
            "{html}"
        );
        assert!(
            html.contains(&format!("--layout-alignment-width:{width}px;")),
            "{html}"
        );
        assert!(html.contains("astryx-layout__middle--align"), "{html}");
    }
}
