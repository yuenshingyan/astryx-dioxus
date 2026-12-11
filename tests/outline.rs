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
fn controlled_id_is_authoritative_including_empty_and_unmatched_values() {
    let mut dom = VirtualDom::new(|| {
        let items = ["first", "second"]
            .map(|id| OutlineItem {
                id: id.into(),
                label: id.into(),
                level: 2,
            })
            .to_vec();
        rsx! {
            Outline { items: items.clone(), active_id: "second" }
            Outline { items: items.clone(), active_id: "" }
            Outline { items: items.clone(), active_id: "unknown" }
            Outline { items }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let navs: Vec<_> = html.split("</nav>").take(4).collect();
    assert_eq!(navs.len(), 4, "{html}");
    for (nav, expected) in navs.iter().zip([Some("second"), None, None, Some("first")]) {
        assert_eq!(nav.matches("<a ").count(), 2, "{nav}");
        assert_eq!(
            nav.matches("aria-current=").count(),
            usize::from(expected.is_some()),
            "{nav}"
        );
        if let Some(id) = expected {
            let selected = nav
                .split("<a ")
                .skip(1)
                .find(|link| link.contains("aria-current=\"location\""))
                .expect("one current link");
            assert!(selected.contains(&format!("href=\"#{id}\"")), "{nav}");
            assert!(!nav.contains(" hidden"), "{nav}");
        } else {
            assert!(nav.contains(" hidden"), "{nav}");
        }
    }
}

#[test]
fn renders_all_heading_levels_in_one_ordered_tab_sequence() {
    let mut dom = VirtualDom::new(|| {
        let items = (1..=6)
            .map(|level| OutlineItem {
                id: format!("heading-{level}"),
                label: format!("Heading {level}"),
                level,
            })
            .collect();
        rsx! { Outline { items, label: "Six levels" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Six levels\""), "{html}");
    assert_eq!(html.matches("<ul").count(), 1, "{html}");
    assert_eq!(html.matches("<li>").count(), 6, "{html}");
    assert!(!html.contains("tabindex"), "{html}");
    assert!(!html.contains("aria-expanded"), "{html}");
    assert!(!html.contains("role=\"tree"), "{html}");
    let labels: Vec<_> = html
        .split("<a ")
        .skip(1)
        .map(|link| link.split_once("</a>").expect("complete link").0)
        .collect();
    for (index, link) in labels.iter().enumerate() {
        assert!(link.contains(&format!("Heading {}", index + 1)), "{link}");
    }
    let links: Vec<_> = html
        .split("<a ")
        .skip(1)
        .map(|link| link.split_once('>').expect("link opening tag").0)
        .collect();
    assert_eq!(links.len(), 6, "{html}");
    for (index, (attributes, indent)) in links.into_iter().zip([1, 1, 2, 3, 4, 4]).enumerate() {
        let level = index + 1;
        assert!(
            attributes.contains(&format!("href=\"#heading-{level}\"")),
            "{attributes}"
        );
        assert!(
            attributes.contains(&format!("data-level=\"{level}\"")),
            "{attributes}"
        );
        assert!(
            attributes.contains(&format!("data-indent=\"{indent}\"")),
            "{attributes}"
        );
        assert_eq!(attributes.contains("aria-current=\"location\""), level == 1);
    }
}

#[test]
fn controlled_showcase_renders_previous_next_status_and_four_destinations() {
    let mut dom = VirtualDom::new(OutlineExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let controlled = html
        .split_once("id=\"outline-controlled-example\"")
        .expect("controlled showcase")
        .1
        .split_once("</section>")
        .expect("complete controlled section")
        .0;
    assert!(controlled.contains("Outline — Controlled"), "{controlled}");
    assert!(
        controlled.contains("Active section: Details"),
        "{controlled}"
    );
    assert_eq!(controlled.matches("<button").count(), 2, "{controlled}");
    let buttons: Vec<_> = controlled
        .split("<button")
        .skip(1)
        .map(|button| button.split_once("</button>").expect("complete button").0)
        .collect();
    assert!(buttons[0].contains("Previous"), "{controlled}");
    assert!(buttons[1].contains("Next"), "{controlled}");
    let links: Vec<_> = controlled.split("<a ").skip(1).collect();
    assert_eq!(links.len(), 4, "{controlled}");
    for (index, (link, id)) in links
        .iter()
        .zip([
            "ctrl-summary",
            "ctrl-details",
            "ctrl-results",
            "ctrl-next-steps",
        ])
        .enumerate()
    {
        let attributes = link.split_once('>').expect("link attributes").0;
        assert!(attributes.contains(&format!("href=\"#{id}\"")), "{link}");
        assert_eq!(attributes.contains("aria-current=\"location\""), index == 1);
    }
}

#[test]
fn showcase_primary_outline_preserves_pinned_arrangement_and_current_marker() {
    let mut dom = VirtualDom::new(OutlineExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let primary = html.split_once("</nav>").expect("primary outline").0;
    assert!(primary.contains("inline-size:240px"), "{primary}");
    assert!(primary.contains("data-density=\"default\""), "{primary}");
    assert_eq!(primary.matches("<ul").count(), 1, "{primary}");
    assert_eq!(primary.matches("<li>").count(), 5, "{primary}");
    assert_eq!(primary.matches("aria-current=\"location\"").count(), 1);
    assert_eq!(primary.matches("astryx-outline__indicator").count(), 1);
    assert!(primary.contains("aria-hidden=\"true\""), "{primary}");
    assert!(
        primary.contains("--astryx-outline-active-row: 2"),
        "{primary}"
    );
    assert!(!primary.contains(" hidden"), "{primary}");
    let links: Vec<_> = primary.split("<a ").skip(1).collect();
    assert_eq!(links.len(), 5);
    for (index, (link, (id, label, level))) in links
        .iter()
        .zip([
            ("outline-overview", "Overview", 2),
            ("outline-installation", "Installation", 2),
            ("outline-theming", "Theming", 2),
            ("outline-tokens", "Tokens", 3),
            ("outline-accessibility", "Accessibility", 2),
        ])
        .enumerate()
    {
        let (attributes, content) = link.split_once('>').expect("link opening tag");
        assert!(attributes.contains(&format!("href=\"#{id}\"")), "{link}");
        assert!(
            attributes.contains(&format!("data-level=\"{level}\"")),
            "{link}"
        );
        assert!(
            attributes.contains(&format!("data-indent=\"{}\"", level - 1)),
            "{link}"
        );
        assert_eq!(attributes.contains("aria-current=\"location\""), index == 2);
        let label_markup = content.split_once("</a>").expect("link closing tag").0;
        assert!(label_markup.contains(&format!(">{label}</span>")), "{link}");
    }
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
        assert_eq!(
            html.matches(&format!(" href=\"#{id}\"")).count(),
            count,
            "links to #{id}"
        );
        // Match the id attribute, not the link's data-astryx-outline-id.
        assert_eq!(
            html.matches(&format!(" id=\"{id}\"")).count(),
            1,
            "fragment targets for #{id}"
        );
    }
    for text in [
        "Outline — Deep Nesting",
        "Outline — Density",
        "Table of contents, default density",
        "Table of contents, compact density",
        "Outline — Controlled",
        "Active section: Details",
        "Outline — Basic scroll tracking",
        "Outline — Scoped scroll container",
        "Navigate callbacks: flash the heading",
        "useOutlineFromDOM — Article",
        "Add section",
        "Previous",
        "Next",
    ] {
        assert!(html.contains(text), "missing {text}");
    }
}
