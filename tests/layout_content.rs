use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Layout, LayoutContent, SpacingStep};

#[path = "../examples/showcase/layout_content.rs"]
mod showcase;

use showcase::LayoutContentExamples;

#[test]
fn default_adds_one_scroll_owner_without_landmark_or_tab_stop() {
    let html = render_element(rsx! {
        LayoutContent { "Intro" span { "Body" } button { "Continue" } }
    });
    assert_eq!(html.matches("<div").count(), 1);
    assert!(
        html.contains(">Intro<span>Body</span><button>Continue</button></div>"),
        "{html}"
    );
    assert!(html.contains("astryx-layout-content--scrollable"));
    assert!(html.contains("data-astryx-content-scroll="));
    for absent in ["role=", "aria-label=", "tabindex="] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn caller_landmark_and_full_bleed_do_not_install_overflow_naming() {
    let html = render_element(rsx! {
        LayoutContent { id: "body", role: "main", label: "Fallback", "aria-label": "Primary",
            padding: SpacingStep::Zero, class: "caller", "data-test": "kept", "Body"
        }
    });
    for expected in [
        "id=\"body\"",
        "role=\"main\"",
        "aria-label=\"Primary\"",
        "caller",
        "data-test=\"kept\"",
        "astryx-layout-content--full-bleed",
        "--_layout-content-padding:var(--spacing-0)",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert!(!html.contains("data-astryx-content-scroll") && !html.contains("Fallback"));
}

#[test]
fn clipped_region_preserves_the_caller_name() {
    let html =
        render_element(rsx! { LayoutContent { is_scrollable: false, label: "Named", "Body" } });
    assert!(html.contains("aria-label=\"Named\""));
    assert!(!html.contains("--scrollable") && !html.contains("data-astryx-content-scroll"));
}

#[test]
fn explicit_scrollable_true_preserves_default_scroll_owner() {
    let html = render_element(rsx! {
        LayoutContent { is_scrollable: true, "Intro" span { "Body" } }
    });
    assert_eq!(html.matches("<div").count(), 1);
    assert!(html.contains("astryx-layout-content--scrollable"), "{html}");
    assert!(html.contains("data-astryx-content-scroll="), "{html}");
    assert!(html.contains(">Intro<span>Body</span></div>"), "{html}");
    assert!(!html.contains("role=") && !html.contains("aria-label="));
}

#[test]
fn optional_landmark_uses_only_the_caller_name() {
    for is_scrollable in [true, false] {
        for label in [None, Some("Primary content".to_owned())] {
            let html = render_element(rsx! {
                LayoutContent { role: "main", label: label.clone(), is_scrollable,
                    article { h2 { "Caller heading" } p { "Caller content" } }
                }
            });
            assert!(html.contains("role=\"main\""), "{html}");
            assert_eq!(html.contains("aria-label="), label.is_some(), "{html}");
            if let Some(label) = label {
                assert!(html.contains(&format!("aria-label=\"{label}\"")), "{html}");
            }
            assert!(!html.contains("data-astryx-content-scroll"), "{html}");
            assert!(
                html.contains(
                    "><article><h2>Caller heading</h2><p>Caller content</p></article></div>"
                ),
                "{html}"
            );
        }
    }
}

#[test]
fn every_explicit_spacing_step_publishes_a_local_override() {
    for (padding, token) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0-5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1-5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        let html = render_element(rsx! {
            Layout { padding: SpacingStep::Four,
                LayoutContent { padding, span { "Direct child" } }
            }
        });
        assert!(
            html.contains("--layout-padding-own-outer-x:var(--spacing-4)"),
            "{html}"
        );
        assert!(
            html.contains(&format!("--_layout-content-padding:var(--spacing-{token})")),
            "{html}"
        );
        assert_eq!(
            html.contains("astryx-layout-content--full-bleed"),
            padding == SpacingStep::Zero
        );
        assert!(html.contains("><span>Direct child</span></div>"), "{html}");
    }
}

#[test]
fn named_recipes_retain_their_content_and_surrounding_bands() {
    let html = render_element(rsx! { LayoutContentExamples {} });
    let basic = html
        .split_once("<h3>LayoutContent — Basic</h3>")
        .unwrap()
        .1
        .split_once("<h3>LayoutContent</h3>")
        .unwrap()
        .0;
    let showcase = html
        .split_once("<h3>LayoutContent</h3>")
        .unwrap()
        .1
        .split_once("<h3>Overflow naming</h3>")
        .unwrap()
        .0;

    for (recipe, has_panel_and_footer) in [(basic, false), (showcase, true)] {
        assert_eq!(
            recipe.matches("class=\"astryx-layout-header ").count(),
            1,
            "{recipe}"
        );
        assert_eq!(
            recipe.matches("class=\"astryx-layout-footer ").count(),
            usize::from(has_panel_and_footer),
            "{recipe}"
        );
        assert_eq!(
            recipe.matches("astryx-layout-panel ").count(),
            usize::from(has_panel_and_footer),
            "{recipe}"
        );
        assert_eq!(
            recipe.matches("data-divider=\"true\"").count(),
            if has_panel_and_footer { 2 } else { 1 }
        );
        assert_eq!(
            recipe.matches("astryx-layout-content--scrollable").count(),
            1
        );
        assert!(!recipe.contains("--_layout-content-padding:"), "{recipe}");
    }
    assert!(basic.contains("LayoutContent fills the remaining space and scrolls when its content overflows, while the header stays fixed."));
    assert!(showcase.contains("LayoutContent provides automatic padding and scroll containment. It fills the remaining space between the header and footer."));
    assert!(showcase.contains("Content that overflows will scroll within this area while the header and footer remain fixed."));
}

#[test]
fn showcase_patterns_render_named_native_roots_and_real_layout_slots() {
    let html = render_element(rsx! { LayoutContentExamples {} });
    for title in ["LayoutContent — Basic", "LayoutContent"] {
        assert!(html.contains(&format!("<h3>{title}</h3>")), "{html}");
    }
    for (id, label) in [("basic", "Main Content"), ("showcase", "Main Content Area")] {
        let id_attr = format!("id=\"layout-content-{id}\"");
        let root = html
            .split('<')
            .filter_map(|node| node.split_once('>'))
            .map(|(tag, _)| tag)
            .find(|tag| tag.contains(&id_attr))
            .unwrap();
        assert!(
            root.starts_with("div ") && root.contains("role=\"region\""),
            "{root}"
        );
        assert!(root.contains(&format!("aria-label=\"{label}\"")), "{root}");
        assert!(!root.contains("--open-header"), "{root}");
        assert_eq!(root.contains("--open-start"), id == "basic", "{root}");
        assert_eq!(root.contains("--open-footer"), id == "basic", "{root}");
    }
}
