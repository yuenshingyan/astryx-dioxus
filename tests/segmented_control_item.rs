use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{SegmentedControl, SegmentedControlItem};

#[path = "../examples/showcase/segmented_control_item.rs"]
mod showcase;

use showcase::SegmentedControlItemExamples;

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
    assert!(board.contains("aria-checked=\"false\"") && board.contains("tabindex=\"-1\""));
    assert!(!board.contains("aria-disabled=") && !board.contains("aria-label="));
    let chart = buttons[1];
    assert!(chart.contains("role=\"radio\"") && chart.contains("data-value=\"chart\""));
    assert!(chart.contains("aria-checked=\"true\"") && chart.contains("tabindex=\"0\""));
    assert!(chart.contains("aria-disabled=\"true\""));
    assert!(
        !chart
            .split_ascii_whitespace()
            .any(|attr| attr == "disabled" || attr.starts_with("disabled="))
    );
}

#[test]
fn showcase_renders_both_named_item_templates() {
    let mut dom = VirtualDom::new(SegmentedControlItemExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"segmented-control-item-basic\">SegmentedControlItem — Basic<"));
    assert!(html.contains("id=\"segmented-control-item-showcase\">SegmentedControlItem<"));
}
