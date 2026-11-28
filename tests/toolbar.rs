use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, SectionDivider, Tab, TabList, Toolbar, ToolbarOrientation,
};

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
