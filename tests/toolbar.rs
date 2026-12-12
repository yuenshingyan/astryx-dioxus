use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, SectionDivider, SectionVariant, Selector, SizeProvider, SpacingStep, Tab,
    TabList, TextInput, Toolbar, ToolbarOrientation,
};

#[component]
fn InheritedControls() -> Element {
    rsx! {
        Button { label: "Apply" }
        TextInput { label: "Search", value: String::new(), on_change: |_| {} }
        TabList { label: "Views", value: "all", on_change: |_| {},
            Tab { value: "all", label: "All" }
        }
        Selector { label: "Status", options: Vec::new(), value: None, on_change: |_| {} }
    }
}

fn assert_control_size(html: &str, class: &str, size: &str, count: usize) {
    let size_attribute = format!("data-size=\"{size}\"");
    let controls = html
        .split('<')
        .filter_map(|element| element.split_once('>').map(|(tag, _)| tag))
        .filter(|tag| {
            tag.split_once(" class=\"")
                .and_then(|(_, rest)| rest.split_once('"'))
                .is_some_and(|(classes, _)| classes.split_ascii_whitespace().any(|c| c == class))
        })
        .collect::<Vec<_>>();
    assert_eq!(controls.len(), count, "expected {count} {class}: {html}");
    for control in controls {
        assert!(
            control
                .split_ascii_whitespace()
                .any(|attr| attr == size_attribute),
            "expected {size_attribute} on {class}: {control}"
        );
    }
}

fn assert_inherited_sizes(html: &str, size: &str) {
    for class in [
        "astryx-toolbar",
        "astryx-button",
        "astryx-text-input",
        "astryx-tab-list",
        "astryx-tab",
        "astryx-selector__control",
    ] {
        assert_control_size(html, class, size, 1);
    }
}

#[test]
fn toolbar_defaults_to_horizontal_medium_and_delegates_transparent_chrome() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SizeProvider { size: ElementSize::Large,
                Toolbar { label: "Actions", end_content: rsx! { InheritedControls {} } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "class=\"astryx-section\" data-variant=\"transparent\"",
        "--container-padding-block-start:var(--spacing-2)",
        "--container-padding-block-end:var(--spacing-2)",
        "aria-orientation=\"horizontal\"",
        "--_toolbar-gap:var(--spacing-1);",
        "astryx-toolbar__end",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    for absent in [
        "astryx-section--divider-",
        "astryx-toolbar__start",
        "data-center=",
    ] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
    assert_inherited_sizes(&html, "md");
    assert!(!html.contains("data-size=\"lg\""), "{html}");
}

#[test]
fn explicit_sizes_cascade_and_section_owns_variants_and_divider_edges() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toolbar { label: "Batch actions", size: ElementSize::Small, variant: SectionVariant::MUTED,
                dividers: vec![SectionDivider::Top, SectionDivider::Start],
                start_content: rsx! { InheritedControls {} },
            }
            Toolbar { label: "Panel actions", size: ElementSize::Large, variant: SectionVariant::SECTION,
                dividers: vec![SectionDivider::Bottom, SectionDivider::End],
                start_content: rsx! { InheritedControls {} },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let muted_section = "class=\"astryx-section astryx-section--divider-top astryx-section--divider-start\" data-variant=\"muted\"";
    let panel_section = "class=\"astryx-section astryx-section--divider-bottom astryx-section--divider-end\" data-variant=\"section\"";
    let (muted, panel) = html
        .split_once(panel_section)
        .unwrap_or_else(|| panic!("missing {panel_section}: {html}"));
    assert!(
        muted.contains(muted_section),
        "missing {muted_section}: {html}"
    );
    assert_inherited_sizes(muted, "sm");
    assert_inherited_sizes(panel, "lg");
}

#[test]
fn toolbar_size_is_scoped_to_its_children_not_siblings() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SizeProvider { size: ElementSize::Large,
                Toolbar { label: "Compact card actions", size: ElementSize::Small,
                    start_content: rsx! { Button { label: "Filter" } },
                    end_content: rsx! { Button { label: "Add" } },
                }
                div { id: "outside-toolbar", InheritedControls {} }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (toolbar, outside) = html.split_once("id=\"outside-toolbar\"").unwrap();
    assert_control_size(toolbar, "astryx-toolbar", "sm", 1);
    assert_control_size(toolbar, "astryx-button", "sm", 2);
    for class in [
        "astryx-button",
        "astryx-text-input",
        "astryx-tab-list",
        "astryx-tab",
        "astryx-selector__control",
    ] {
        assert_control_size(outside, class, "lg", 1);
    }
    assert!(!toolbar.contains("<nav"), "{toolbar}");
}

#[test]
fn toolbar_uses_the_full_gap_scale() {
    const GAPS: [(SpacingStep, &str); 11] = [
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
    ];
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for (gap, token) in GAPS {
                Toolbar { key: "{token}", label: "Actions", gap }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (_, token) in GAPS {
        let expected = format!("--_toolbar-gap:var(--spacing-{token});");
        assert!(html.contains(&expected), "missing {expected}: {html}");
    }
}

#[test]
fn toolbar_names_three_slots_and_passes_size_to_buttons() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toolbar { label: "Document", id: "tools", size: ElementSize::Small, orientation: ToolbarOrientation::Vertical,
                start_content: rsx! { Button { label: "Edit" } }, center_content: rsx! { "Center" }, end_content: rsx! { "End" },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "role=\"toolbar\"",
        "aria-label=\"Document\"",
        "aria-orientation=\"vertical\"",
        "id=\"tools\"",
        "data-center=\"true\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("data-size=\"sm\"").count(), 2, "{html}");
}

#[test]
fn center_only_toolbar_keeps_three_lanes_even_with_vertical_navigation() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toolbar { label: "Centered actions", orientation: ToolbarOrientation::Vertical,
                center_content: rsx! { Button { label: "Center action" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Centered actions\""), "{html}");
    assert!(html.contains("aria-orientation=\"vertical\""), "{html}");
    assert!(html.contains("data-center=\"true\""), "{html}");
    let start = html.find("class=\"astryx-toolbar__start\"").unwrap();
    let center = html.find("class=\"astryx-toolbar__center\"").unwrap();
    let end = html.find("class=\"astryx-toolbar__end\"").unwrap();
    assert!(start < center && center < end, "{html}");
    assert!(!html[start..center].contains("Center action"), "{html}");
    assert!(html[center..end].contains("Center action"), "{html}");
    assert!(!html[end..].contains("Center action"), "{html}");
}

#[test]
fn start_only_toolbar_omits_center_and_end_lanes() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toolbar { label: "Start actions",
                start_content: rsx! { Button { label: "Apply" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Start actions\""), "{html}");
    assert!(html.contains("class=\"astryx-toolbar__start\""), "{html}");
    assert!(html.contains("Apply"), "{html}");
    assert!(!html.contains("astryx-toolbar__center"), "{html}");
    assert!(!html.contains("astryx-toolbar__end"), "{html}");
    assert!(!html.contains("data-center="), "{html}");
}

#[test]
fn tabbed_toolbar_delegates_rail_selection_and_size() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toolbar { label: "Section navigation", size: ElementSize::Large,
                dividers: vec![SectionDivider::Bottom],
                start_content: rsx! {
                    TabList { label: "Views", value: "analytics", on_change: |_| {},
                        Tab { value: "overview", label: "Overview" }
                        Tab { value: "analytics", label: "Analytics" }
                    }
                },
                end_content: rsx! { Button { label: "New item" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "astryx-section--divider-bottom",
        "aria-label=\"Section navigation\"",
        "aria-label=\"Views\"",
        "data-tab-value=\"analytics\"",
        "aria-current=\"true\"",
        "New item",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("data-divider="), "{html}");
    for (class, count) in [
        ("astryx-toolbar", 1),
        ("astryx-tab-list", 1),
        ("astryx-tab", 2),
        ("astryx-button", 1),
    ] {
        assert_control_size(&html, class, "lg", count);
    }
}
