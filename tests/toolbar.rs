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
    assert_eq!(html.matches("data-size=\"md\"").count(), 5, "{html}");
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
    for expected in [
        "class=\"astryx-section astryx-section--divider-top astryx-section--divider-start\" data-variant=\"muted\"",
        "class=\"astryx-section astryx-section--divider-bottom astryx-section--divider-end\" data-variant=\"section\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    for size in ["sm", "lg"] {
        assert_eq!(
            html.matches(&format!("data-size=\"{size}\"")).count(),
            5,
            "{html}"
        );
    }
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
    assert_eq!(html.matches("data-size=\"lg\"").count(), 4, "{html}");
}
