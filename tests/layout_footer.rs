use dioxus::core::{AttributeValue, Mutation};
use dioxus::events::{onclick, onmounted};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{LayoutFooter, SizeValue, SpacingStep};

#[path = "../examples/showcase/layout_footer.rs"]
mod showcase;
#[path = "../src/toast/pattern.rs"]
mod toast_pattern;

use showcase::LayoutFooterExamples;

#[test]
fn default_footer_adds_no_landmark_or_divider() {
    let html = render_element(rsx! { LayoutFooter { "Actions" } });
    assert_eq!(html.matches("<div").count(), 2);
    assert!(html.contains("astryx-layout-footer__inner") && html.contains("Actions"));
    for absent in [
        "role=",
        "aria-label=",
        "tabindex=",
        "data-divider=",
        "data-variant=",
        "data-size=",
        "data-color=",
    ] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn outer_attributes_and_full_bleed_have_separate_owners() {
    let html = render_element(rsx! {
        LayoutFooter { id: "footer", class: "caller", role: "contentinfo", label: "Fallback",
            "aria-label": "Site information", "aria-describedby": "info", "data-testid": "band",
            has_divider: false, "data-divider": "true", height: SizeValue::from(72),
            style: "height:80px", padding: SpacingStep::Zero, nav { "Actions" }
        }
    });
    let (outer, inner) = html.split_once('>').unwrap();
    for expected in [
        "id=\"footer\"",
        "class=\"astryx-layout-footer caller\"",
        "data-testid=\"band\"",
        "aria-describedby=\"info\"",
        "role=\"contentinfo\"",
        "aria-label=\"Site information\"",
        "--_layout-footer-height:72px;height:80px",
    ] {
        assert!(outer.contains(expected), "{html}");
    }
    assert_eq!(html.matches("aria-label=").count(), 1, "{html}");
    assert!(!outer.contains("data-divider"));
    assert!(inner.contains("--_layout-footer-padding:var(--spacing-0)"));
    assert!(inner.contains("<nav>Actions</nav>"));
}

#[test]
fn all_padding_steps_use_spacing_tokens_and_css_height_stays_on_the_band() {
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
            LayoutFooter { padding, height: SizeValue::from("3rem"), has_divider: true,
                "data-divider": "spoof", "Content"
            }
        });
        let (outer, inner) = html.split_once('>').unwrap();
        assert!(outer.contains("--_layout-footer-height:3rem;"), "{html}");
        assert!(outer.contains("data-divider=\"true\""), "{html}");
        assert!(!html.contains("spoof"), "{html}");
        assert!(
            inner.contains(&format!("--_layout-footer-padding:var(--spacing-{token});")),
            "{html}"
        );
    }
}

#[test]
fn native_mount_and_click_listeners_target_the_outer_band() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            LayoutFooter { id: "native-footer", attributes: vec![onmounted(|_| {}), onclick(|_| {})],
                button { "Continue" }
            }
        }
    });
    let mutations = dom.rebuild_to_vec();
    let root = mutations
        .edits
        .iter()
        .find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: "id",
                value: AttributeValue::Text(value),
                id,
                ..
            } if value == "native-footer" => Some(*id),
            _ => None,
        })
        .expect("footer ID mutation");
    for event in ["mounted", "click"] {
        let targets: Vec<_> = mutations
            .edits
            .iter()
            .filter_map(|edit| match edit {
                Mutation::NewEventListener { name, id } if name == event => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(targets, [root], "{event} should target the outer band");
    }
}

#[test]
fn showcase_patterns_use_native_footer_and_content_slots() {
    let html = render_element(rsx! { LayoutFooterExamples {} });
    let named_examples = html.split("id=\"layout-footer-probe\"").next().unwrap();
    assert_eq!(named_examples.matches("data-height=\"fill\"").count(), 2);
    assert_eq!(
        named_examples.matches("astryx-demo-toast-viewport").count(),
        1
    );
    assert!(!named_examples.contains("<output"));
    let mut layouts = named_examples
        .split("class=\"astryx-layout__inner\"")
        .skip(1);
    for (id, has_sidebar) in [("showcase", true), ("actions", false)] {
        let layout = layouts.next().unwrap();
        let (middle, footer) = layout.split_once("class=\"astryx-layout-footer ").unwrap();
        assert_eq!(middle.contains("astryx-layout-panel--start"), has_sidebar);
        assert_eq!(middle.contains("astryx-layout-header__inner"), has_sidebar);
        assert!(middle.contains("astryx-layout-content--scrollable"));
        let (root, content) = footer.split_once('>').unwrap();
        assert!(
            root.contains(&format!("id=\"layout-footer-{id}\"")),
            "{root}"
        );
        assert!(root.contains("data-divider=\"true\""), "{root}");
        assert!(!root.contains("role="), "{root}");
        assert!(content.contains("Cancel") && content.contains("Save"));
    }
    assert!(layouts.next().is_none());
}
