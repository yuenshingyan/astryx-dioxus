use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, SectionVariant, TableSelectionSummary, TableSelectionToolbar,
};

#[component]
fn SizedSelection(size: ElementSize, variant: SectionVariant) -> Element {
    rsx! {
        TableSelectionToolbar {
            size, variant,
            selection: TableSelectionSummary { selected_count: 3, clear_selection: EventHandler::new(|()| {}) },
            start_content: rsx! { Button { label: "Archive" } },
        }
    }
}

#[test]
fn zero_selection_omits_toolbar() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TableSelectionToolbar { selection: TableSelectionSummary { selected_count: 0, clear_selection: EventHandler::new(|()| {}) } }
        }
    });
    dom.rebuild_in_place();
    assert!(!render(&dom).contains("toolbar"));
}

#[test]
fn selected_rows_show_named_toolbar_and_custom_count() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TableSelectionToolbar { selection: TableSelectionSummary { selected_count: 7, clear_selection: EventHandler::new(|()| {}) },
                render_selection_label: Callback::new(|count| rsx! { "{count} reports" }), clear_label: "Clear selection",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "aria-label=\"Bulk actions\"",
        "data-size=\"sm\"",
        "data-variant=\"muted\"",
        "7 reports",
        "Clear selection",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn surfaces_and_sizes_forward_to_toolbar_and_actions() {
    for (size, variant, surface) in [
        (ElementSize::Small, SectionVariant::MUTED, "muted"),
        (ElementSize::Medium, SectionVariant::SECTION, "section"),
        (
            ElementSize::Large,
            SectionVariant::TRANSPARENT,
            "transparent",
        ),
    ] {
        let mut dom =
            VirtualDom::new_with_props(SizedSelection, SizedSelectionProps { size, variant });
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            html.contains(&format!("data-variant=\"{surface}\"")),
            "{html}"
        );
        let size_attr = format!("data-size=\"{}\"", size.as_str());
        let toolbar = html
            .split('>')
            .find(|tag| tag.contains("role=\"toolbar\""))
            .unwrap();
        assert!(toolbar.contains(&size_attr), "{html}");
        let buttons = html.split("<button").skip(1).collect::<Vec<_>>();
        assert_eq!(buttons.len(), 2, "{html}");
        for button in buttons {
            assert!(
                button.split('>').next().unwrap().contains(&size_attr),
                "{html}"
            );
        }
        assert!(html.contains("3 selected"), "{html}");
        assert!(html.contains("Unselect All"), "{html}");
    }
}
