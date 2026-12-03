use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ElementSize, SideNavItem, SizeProvider};

#[test]
fn omitted_state_is_enabled_unselected_and_medium() {
    let html =
        render_element(rsx! { SideNavItem { label: "Default destination", href: "/default" } });
    assert!(html.contains("<a "), "{html}");
    assert!(html.contains("href=\"/default\""), "{html}");
    assert!(html.contains("data-size=\"md\""), "{html}");
    for attribute in [
        "aria-current",
        "aria-disabled",
        "aria-expanded",
        "aria-controls",
    ] {
        assert!(!html.contains(attribute), "unexpected {attribute}: {html}");
    }
}

#[test]
fn sizes_resolve_explicit_small_medium_large_and_inherited_default() {
    for (size, expected) in [
        (ElementSize::Small, "sm"),
        (ElementSize::Medium, "md"),
        (ElementSize::Large, "lg"),
    ] {
        let html = render_element(rsx! {
            SizeProvider { size: ElementSize::Large,
                SideNavItem { label: "Explicit", size }
                SideNavItem { label: "Inherited" }
            }
        });
        assert!(
            html.contains(&format!("data-size=\"{expected}\"")),
            "{html}"
        );
        assert_eq!(
            html.matches("data-size=\"lg\"").count(),
            if expected == "lg" { 2 } else { 1 },
            "{html}"
        );
        assert_eq!(html.matches("data-size=").count(), 2, "{html}");
        assert!(
            !html.contains("aria-current") && !html.contains("aria-disabled"),
            "{html}"
        );
    }
}

#[test]
fn selection_chooses_filled_icon_and_falls_back_to_outline() {
    for (is_selected, has_selected_icon, expected_icon) in [
        (false, true, "outline-glyph"),
        (true, true, "filled-glyph"),
        (true, false, "outline-glyph"),
    ] {
        let selected_icon = has_selected_icon.then(|| rsx! { span { "filled-glyph" } });
        let html = render_element(rsx! {
            SideNavItem { label: "Destination", href: "/destination", is_selected,
                icon: rsx! { span { "outline-glyph" } }, selected_icon,
            }
        });
        assert!(html.contains(expected_icon), "{html}");
        let unused_icon = if expected_icon == "filled-glyph" {
            "outline-glyph"
        } else {
            "filled-glyph"
        };
        assert!(!html.contains(unused_icon), "{html}");
        assert!(html.contains("aria-hidden=\"true\""), "{html}");
        assert_eq!(
            html.matches("aria-current=\"page\"").count(),
            usize::from(is_selected),
            "{html}"
        );
    }
}

#[test]
fn boolean_disclosure_starts_expanded_with_named_mounted_group() {
    let html = render_element(rsx! {
        SideNavItem { label: "Parent", collapsible: true,
            SideNavItem { label: "Child", href: "/child" }
        }
    });
    let (control, children) = html.split_once("</button>").expect("whole-row toggle");
    assert!(control.contains("aria-expanded=\"true\""), "{html}");
    let group_id = control
        .split_once("aria-controls=\"")
        .and_then(|(_, tail)| tail.split_once('"'))
        .expect("controlled group ID")
        .0;
    assert!(children.contains(&format!("id=\"{group_id}\"")), "{html}");
    assert!(children.contains("role=\"group\""), "{html}");
    assert!(children.contains("aria-label=\"Parent\""), "{html}");
    assert!(children.contains("href=\"/child\""), "{html}");
    assert!(
        !children.contains(" hidden") && !children.contains(" inert"),
        "{html}"
    );
}
