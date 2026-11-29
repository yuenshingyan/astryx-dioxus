use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Outline, OutlineDensity, OutlineItem};

#[path = "../examples/showcase/outline.rs"]
mod showcase;

use showcase::OutlineExamples;

#[test]
fn renders_named_navigation_and_encodes_fragment_ids() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Outline { active_id: "Café#part", items: vec![OutlineItem {
                id: "Café#part".into(), label: "Details".into(), level: 3,
            }] }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "<nav",
        "aria-label=\"Table of contents\"",
        "href=\"#Caf%C3%A9%23part\"",
        "aria-current=\"location\"",
        "Details",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
}

#[test]
fn indicator_uses_the_visible_row_and_stays_hidden_without_a_match() {
    let mut dom = VirtualDom::new(|| {
        let items = ["intro", "", "api"]
            .map(|id| OutlineItem {
                id: id.into(),
                label: id.into(),
                level: 2,
            })
            .to_vec();
        rsx! {
            Outline { items: items.clone(), active_id: "api", density: OutlineDensity::Compact }
            Outline { items, active_id: "missing" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (compact, default) = html.split_once("</nav>").expect("two navigation landmarks");
    assert!(compact.contains("data-density=\"compact\""), "{html}");
    assert_eq!(compact.matches("<li>").count(), 2, "{html}");
    assert!(
        compact.contains("class=\"astryx-outline__indicator\" aria-hidden=\"true\""),
        "{html}"
    );
    assert!(compact.contains("--astryx-outline-active-row: 1"), "{html}");
    assert!(!compact.contains(" hidden"), "{html}");
    assert!(default.contains("data-density=\"default\""), "{html}");
    assert!(default.contains(" hidden"), "{html}");
    assert!(!default.contains("aria-current"), "{html}");
}

#[test]
fn showcase_renders_pinned_patterns_with_matching_fragment_targets() {
    let mut dom = VirtualDom::new(OutlineExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, count) in [
        ("outline-theming", 1),
        ("deep-color", 1),
        ("density-configuration", 2),
        ("ctrl-details", 1),
    ] {
        assert_eq!(html.matches(&format!("href=\"#{id}\"")).count(), count);
        assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1);
    }
    for text in [
        "Outline — Deep Nesting",
        "Outline — Density",
        "Table of contents, default density",
        "Table of contents, compact density",
        "Outline — Controlled",
        "Active section: Details",
        "Previous",
        "Next",
    ] {
        assert!(html.contains(text), "missing {text}");
    }
}
