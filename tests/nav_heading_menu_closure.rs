use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ElementSize, NavHeadingMenu, NavHeadingMenuItem};

#[test]
fn each_menu_size_flows_to_all_rows_without_affecting_siblings() {
    for (size, name) in [
        (ElementSize::Small, "sm"),
        (ElementSize::Medium, "md"),
        (ElementSize::Large, "lg"),
    ] {
        let html = render_element(rsx! {
            NavHeadingMenu { size,
                NavHeadingMenuItem { label: rsx! { "Action" } }
                div { role: "separator" }
                span { "Custom content" }
                NavHeadingMenuItem { label: rsx! { "Unavailable" }, is_disabled: true }
            }
            NavHeadingMenu {
                NavHeadingMenuItem { label: rsx! { "Default sibling" } }
            }
        });
        let expected = if name == "md" { 5 } else { 3 };
        assert_eq!(
            html.matches(&format!("data-size=\"{name}\"")).count(),
            expected,
            "{html}"
        );
        assert_eq!(html.matches("role=\"menu\"").count(), 2, "{html}");
        assert_eq!(html.matches("role=\"menuitem\"").count(), 3, "{html}");
        assert_eq!(html.matches("tabindex=\"-1\"").count(), 3, "{html}");
        assert!(html.contains("aria-disabled=\"true\""), "{html}");
        assert!(html.contains("<span>Custom content</span>"), "{html}");
        assert!(html.contains("role=\"separator\""), "{html}");
        if name != "md" {
            assert_eq!(html.matches("data-size=\"md\"").count(), 2, "{html}");
        }
    }
}

#[test]
fn arbitrary_minimum_overrides_inline_style_for_every_size() {
    for size in [ElementSize::Small, ElementSize::Medium, ElementSize::Large] {
        let html = render_element(rsx! {
            NavHeadingMenu {
                size, min_width: Some("calc(100px + 23px)".into()),
                style: "color:red;min-width:999px",
                NavHeadingMenuItem { label: rsx! { "Product" } }
            }
        });
        assert!(
            html.contains("color:red;min-width:999px;min-width:calc(100px + 23px)"),
            "{html}"
        );
    }
}
