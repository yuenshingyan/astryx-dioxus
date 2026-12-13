use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ElementSize, SegmentedControl, SegmentedControlItem, SegmentedControlLayout, SizeProvider,
};

#[path = "../examples/showcase/segmented_control.rs"]
mod showcase;

use showcase::SegmentedControlExamples;

#[test]
fn controlled_group_renders_one_checked_radio_and_preserves_content_names() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SegmentedControl { label: "Display mode", value: "grid", on_change: |_| {},
                SegmentedControlItem { value: "list", label: "Full list name" }
                SegmentedControlItem { value: "grid", label: "Grid", is_label_hidden: true,
                    icon: rsx! { span { "Grid glyph" } } }
                SegmentedControlItem { value: "table", label: "Table", is_disabled: true,
                    icon: rsx! { span { "Table glyph" } } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let buttons: Vec<_> = html.split("<button ").skip(1).collect();
    assert_eq!(buttons.len(), 3);
    assert!(html.contains("role=\"radiogroup\"") && html.contains("aria-label=\"Display mode\""));
    assert!(html.contains("data-size=\"md\"") && !html.contains("data-fill="));
    assert_eq!(html.matches("role=\"radio\"").count(), 3);
    assert_eq!(html.matches("aria-checked=\"true\"").count(), 1);
    assert_eq!(
        buttons
            .iter()
            .filter(|button| has_tab_index(button, "0"))
            .count(),
        1,
        "{html}"
    );
    assert!(buttons[0].contains(">Full list name</span>"));
    assert!(buttons[1].contains("aria-checked=\"true\"") && has_tab_index(buttons[1], "0"));
    assert!(
        buttons[1].contains("aria-label=\"Grid\"") && buttons[1].contains("aria-hidden=\"true\"")
    );
    assert!(!buttons[1].contains(">Grid</span>"));
    assert!(buttons[2].contains("aria-disabled=\"true\"") && buttons[2].contains(">Table</span>"));
}

#[test]
fn disabled_reason_describes_each_segment_and_retains_the_selected_tab_stop() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SizeProvider { size: ElementSize::Small,
                SegmentedControl { label: "Archived view", value: "list", on_change: |_| {},
                    is_disabled: true, disabled_message: "Archived workspaces cannot change view.",
                    layout: SegmentedControlLayout::Fill, size: ElementSize::Large,
                    SegmentedControlItem { value: "grid", label: "Grid" }
                    SegmentedControlItem { value: "list", label: "List" }
                }
                SegmentedControl { label: "Live view", value: "grid", on_change: |_| {},
                    disabled_message: "Not for enabled groups",
                    SegmentedControlItem { value: "grid", label: "Grid" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-size=\"lg\"") && html.contains("data-size=\"sm\""));
    assert_eq!(html.matches("data-fill=\"true\"").count(), 1);
    let reason = html
        .split("aria-describedby=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap();
    let buttons: Vec<_> = html
        .split("<button ")
        .skip(1)
        .filter_map(|part| part.split_once("</button>"))
        .map(|(button, _)| button)
        .collect();
    assert_eq!(buttons.len(), 3);
    for button in &buttons[..2] {
        assert!(button.contains("aria-disabled=\"true\""));
        assert!(button.contains(&format!("aria-describedby=\"{reason}\"")));
    }
    assert!(has_tab_index(buttons[0], "-1"), "{}", buttons[0]);
    assert!(has_tab_index(buttons[1], "0") && buttons[1].contains("aria-checked=\"true\""));
    assert!(html.contains(&format!("id=\"{reason}\"")));
    assert!(html.contains("Archived workspaces cannot change view."));
    assert!(!buttons[2].contains("aria-disabled=") && !html.contains("Not for enabled groups"));
}

fn has_tab_index(button: &str, expected: &str) -> bool {
    let (tag, _) = button.split_once('>').unwrap();
    tag.split_ascii_whitespace()
        .filter_map(|attribute| attribute.strip_prefix("tabindex="))
        .any(|value| {
            value == expected
                || value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) == Some(expected)
        })
}

fn template_group<'a>(html: &'a str, heading: &str) -> &'a str {
    let section = html
        .split(&format!("id=\"segmented-control-{heading}\""))
        .nth(1)
        .unwrap();
    section
        .split("role=\"radiogroup\"")
        .nth(1)
        .unwrap()
        .split("</div>")
        .next()
        .unwrap()
}

fn template_buttons(group: &str) -> Vec<&str> {
    group
        .split("<button ")
        .skip(1)
        .map(|part| part.split("</button>").next().unwrap())
        .collect()
}

#[test]
fn assigned_templates_preserve_pinned_options_selection_and_names() {
    let mut dom = VirtualDom::new(SegmentedControlExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for (heading, label, values, labels, selected) in [
        (
            "disabled-item",
            "Data granularity",
            vec!["hourly", "daily", "weekly"],
            vec!["Hourly", "Daily", "Weekly"],
            "hourly",
        ),
        (
            "fill-layout",
            "Time range",
            vec!["daily", "weekly", "monthly"],
            vec!["Daily", "Weekly", "Monthly"],
            "weekly",
        ),
        (
            "icon-only",
            "View mode",
            vec!["grid", "list"],
            vec!["Grid", "List"],
            "grid",
        ),
        (
            "narrow-card",
            "Workspace view",
            vec!["overview", "activity", "members", "billing"],
            vec!["Overview", "Activity", "Members", "Billing"],
            "overview",
        ),
    ] {
        let group = template_group(&html, heading);
        assert!(
            group.contains(&format!("aria-label=\"{label}\"")),
            "{heading}"
        );
        assert_eq!(
            group.contains("data-fill=\"true\""),
            heading == "fill-layout"
        );
        let buttons = template_buttons(group);
        assert_eq!(buttons.len(), values.len());
        assert_eq!(group.matches("aria-checked=\"true\"").count(), 1);
        for ((button, value), label) in buttons.iter().zip(values).zip(labels) {
            assert!(button.contains(&format!("data-value=\"{value}\"")));
            assert_eq!(button.contains("aria-checked=\"true\""), value == selected);
            assert_eq!(has_tab_index(button, "0"), value == selected);
            assert_eq!(
                button.contains("aria-disabled=\"true\""),
                heading == "disabled-item" && value == "weekly"
            );
            if heading == "icon-only" {
                assert!(button.contains(&format!("aria-label=\"{label}\"")));
                assert!(button.contains("aria-hidden=\"true\"") && button.contains("<svg"));
                assert!(!button.contains("astryx-segmented-control__label"));
            } else {
                assert!(button.contains(&format!(">{label}</span>")));
            }
        }
    }
}

#[test]
fn standard_and_with_icons_templates_preserve_pinned_content_and_initial_selection() {
    let mut dom = VirtualDom::new(SegmentedControlExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for heading in ["showcase", "with-icons"] {
        let group = template_group(&html, heading);
        assert!(group.contains("aria-label=\"View mode\""));
        assert!(group.contains("data-size=\"md\""));
        assert!(!group.contains("data-fill="));
        let buttons = template_buttons(group);
        assert_eq!(buttons.len(), 3);
        assert_eq!(group.matches("aria-checked=\"true\"").count(), 1);
        for (button, (value, label)) in
            buttons
                .iter()
                .zip([("grid", "Grid"), ("list", "List"), ("table", "Table")])
        {
            assert!(button.contains(&format!("data-value=\"{value}\"")));
            assert!(button.contains(&format!(">{label}</span>")));
            assert_eq!(button.contains("aria-checked=\"true\""), value == "grid");
            assert_eq!(has_tab_index(button, "0"), value == "grid");
            assert_eq!(has_tab_index(button, "-1"), value != "grid");
            assert!(!button.contains("aria-disabled="));
            assert!(!button.contains("aria-label="));
            assert_eq!(
                button.matches("<svg").count(),
                usize::from(heading == "with-icons")
            );
            if heading == "with-icons" {
                let icon = button.find("astryx-segmented-control__icon").unwrap();
                let text = button.find("astryx-segmented-control__label").unwrap();
                assert!(icon < text);
                assert!(button[icon..text].contains("aria-hidden=\"true\""));
                assert!(button.contains("viewBox=\"0 0 24 24\""));
            } else {
                assert!(!button.contains("astryx-segmented-control__icon"));
            }
        }
    }
}

#[test]
fn showcase_renders_the_named_templates_and_narrow_card() {
    let mut dom = VirtualDom::new(SegmentedControlExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, title) in [
        ("showcase", "SegmentedControl"),
        ("disabled-item", "SegmentedControl — Disabled Item"),
        ("fill-layout", "SegmentedControl — Fill Layout"),
        ("icon-only", "SegmentedControl — Icon Only"),
        ("with-icons", "SegmentedControl — With Icons"),
        ("narrow-card", "In a narrow card"),
    ] {
        assert!(html.contains(&format!("id=\"segmented-control-{id}\">{title}<")));
    }
}
