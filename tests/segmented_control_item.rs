use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ElementSize, SegmentedControl, SegmentedControlItem, SegmentedControlLayout};

#[path = "../examples/showcase/segmented_control_item.rs"]
mod showcase;

use showcase::SegmentedControlItemExamples;

fn tab_index(attributes: &str) -> Option<i32> {
    // Dioxus SSR emits integer attributes without quotes; check the HTML value.
    attributes
        .split_ascii_whitespace()
        .find_map(|attribute| attribute.strip_prefix("tabindex="))?
        .trim_matches('"')
        .parse()
        .ok()
}

#[test]
fn individually_disabled_selected_item_still_renders_as_the_tab_stop() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SegmentedControl { label: "Saved view", value: "chart", on_change: |_| {},
                SegmentedControlItem { value: "board", label: "Board" }
                SegmentedControlItem { value: "chart", label: "Chart", is_disabled: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let buttons: Vec<_> = html
        .split("<button ")
        .skip(1)
        .filter_map(|part| part.split_once('>').map(|(attributes, _)| attributes))
        .collect();
    assert_eq!(buttons.len(), 2);
    let board = buttons[0];
    assert!(board.contains("aria-checked=\"false\""), "{board}");
    assert_eq!(tab_index(board), Some(-1), "{board}");
    assert!(!board.contains("aria-disabled=") && !board.contains("aria-label="));
    let chart = buttons[1];
    assert!(chart.contains("role=\"radio\"") && chart.contains("data-value=\"chart\""));
    assert!(chart.contains("aria-checked=\"true\""), "{chart}");
    assert_eq!(tab_index(chart), Some(0), "{chart}");
    assert!(chart.contains("aria-disabled=\"true\""));
    assert!(
        !chart
            .split_ascii_whitespace()
            .any(|attr| attr == "disabled" || attr.starts_with("disabled="))
    );
}

#[test]
fn visible_and_hidden_labels_preserve_names_and_optional_icon_order() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SegmentedControl { label: "Label combinations", value: "plain", on_change: |_| {},
                SegmentedControlItem { value: "plain", label: "Plain label" }
                SegmentedControlItem { value: "icon", label: "Visible with icon",
                    icon: rsx! { span { "Decorative glyph" } } }
                SegmentedControlItem { value: "hidden", label: "Hidden with icon",
                    is_label_hidden: true, icon: rsx! { span { "Hidden glyph" } } }
                SegmentedControlItem { value: "hidden-plain", label: "Hidden without icon",
                    is_label_hidden: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let buttons: Vec<_> = html
        .split("<button ")
        .skip(1)
        .map(|part| part.split_once("</button>").unwrap().0)
        .collect();
    assert_eq!(buttons.len(), 4);
    assert!(buttons[0].contains(">Plain label</span>"));
    assert!(!buttons[0].contains("astryx-segmented-control__icon"));
    for button in &buttons[..2] {
        assert!(!button.contains("aria-label="), "{button}");
        assert!(!button.contains("data-icon-only="), "{button}");
    }
    let icon = buttons[1].find("astryx-segmented-control__icon").unwrap();
    let label = buttons[1].find("astryx-segmented-control__label").unwrap();
    assert!(icon < label);
    assert!(buttons[1].contains("aria-hidden=\"true\""));
    assert!(buttons[1].contains(">Visible with icon</span>"));
    for (button, label) in buttons[2..]
        .iter()
        .zip(["Hidden with icon", "Hidden without icon"])
    {
        assert!(button.contains(&format!("aria-label=\"{label}\"")));
        assert!(button.contains("data-icon-only=\"true\""));
        assert!(!button.contains("astryx-segmented-control__label"));
    }
    assert!(buttons[2].contains("aria-hidden=\"true\""));
    assert!(!buttons[3].contains("astryx-segmented-control__icon"));
    for button in buttons {
        assert!(!button.contains("aria-disabled="), "{button}");
        assert!(!button.contains("data-own-disabled="), "{button}");
    }
}

#[test]
fn parent_size_and_layout_matrix_keeps_the_same_controlled_item_contract() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for size in [ElementSize::Small, ElementSize::Medium, ElementSize::Large] {
                for layout in [SegmentedControlLayout::Hug, SegmentedControlLayout::Fill] {
                    SegmentedControl { label: "Parent variants", value: "second",
                        on_change: |_| {}, size, layout,
                        SegmentedControlItem { value: "first", label: "First" }
                        SegmentedControlItem { value: "second", label: "Second" }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let groups: Vec<_> = html
        .split("<div ")
        .skip(1)
        .filter(|part| {
            part.split_once('>')
                .unwrap()
                .0
                .contains("role=\"radiogroup\"")
        })
        .map(|part| part.split_once("</div>").unwrap().0)
        .collect();
    assert_eq!(groups.len(), 6);
    for (group, (size, is_fill)) in groups.iter().zip([
        ("sm", false),
        ("sm", true),
        ("md", false),
        ("md", true),
        ("lg", false),
        ("lg", true),
    ]) {
        let (attributes, _) = group.split_once('>').unwrap();
        assert!(attributes.contains(&format!("data-size=\"{size}\"")));
        assert_eq!(attributes.contains("data-fill=\"true\""), is_fill);
        let buttons: Vec<_> = group.split("<button ").skip(1).collect();
        assert_eq!(buttons.len(), 2);
        assert!(buttons[0].contains("data-value=\"first\""));
        assert!(buttons[0].contains("aria-checked=\"false\""));
        assert_eq!(tab_index(buttons[0].split_once('>').unwrap().0), Some(-1));
        assert!(buttons[1].contains("data-value=\"second\""));
        assert!(buttons[1].contains("aria-checked=\"true\""));
        assert_eq!(tab_index(buttons[1].split_once('>').unwrap().0), Some(0));
        for button in buttons {
            let (attributes, _) = button.split_once('>').unwrap();
            assert!(attributes.contains("role=\"radio\""));
            assert!(!attributes.contains("data-size=") && !attributes.contains("data-fill="));
            assert!(!attributes.contains("aria-disabled="));
        }
    }
}

#[test]
fn showcase_renders_both_named_item_templates() {
    let mut dom = VirtualDom::new(SegmentedControlItemExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"segmented-control-item-basic\">SegmentedControlItem — Basic<"));
    assert!(html.contains("id=\"segmented-control-item-showcase\">SegmentedControlItem<"));

    let basic = html
        .split_once("id=\"segmented-control-item-basic\"")
        .unwrap()
        .1
        .split_once("<h2")
        .unwrap()
        .0;
    let showcase = html
        .split_once("id=\"segmented-control-item-showcase\"")
        .unwrap()
        .1
        .split_once("<h3")
        .unwrap()
        .0;
    for (template, labels, has_icons) in [
        (basic, &["Board", "List", "Timeline"][..], false),
        (showcase, &["Board", "List", "Timeline", "Chart"][..], true),
    ] {
        assert_eq!(template.matches("role=\"radiogroup\"").count(), 1);
        assert!(template.contains("aria-label=\"View mode\""));
        let buttons: Vec<_> = template
            .split("<button ")
            .skip(1)
            .map(|part| part.split_once("</button>").unwrap().0)
            .collect();
        assert_eq!(buttons.len(), labels.len());
        for (button, label) in buttons.iter().zip(labels) {
            let (attributes, content) = button.split_once('>').unwrap();
            assert!(attributes.contains("role=\"radio\""));
            assert!(attributes.contains(&format!("data-value=\"{}\"", label.to_lowercase())));
            assert!(content.contains(&format!(">{label}</span>")));
            assert!(!attributes.contains("aria-label="));
            let is_selected = *label == "Board";
            assert!(attributes.contains(&format!("aria-checked=\"{is_selected}\"")));
            assert_eq!(
                tab_index(attributes),
                Some(if is_selected { 0 } else { -1 })
            );
            assert_eq!(
                attributes.contains("aria-disabled=\"true\""),
                *label == "Chart"
            );
            assert_eq!(content.contains("<svg"), has_icons);
            if has_icons {
                let icon = content.find("astryx-segmented-control__icon").unwrap();
                let text = content.find("astryx-segmented-control__label").unwrap();
                assert!(icon < text);
                assert!(content[..text].contains("aria-hidden=\"true\""));
            } else {
                assert!(!content.contains("astryx-segmented-control__icon"));
            }
        }
    }
    assert!(showcase.contains("astryx-center"));
}
