use dioxus::prelude::*;

use astryx_dioxus::{Center, Icon, SegmentedControl, SegmentedControlItem};

#[component]
pub(super) fn SegmentedControlItemExamples() -> Element {
    rsx! {
        section { id: "segmented-control-item-examples",
            SegmentedControlItemBasic {}
            SegmentedControlItemShowcase {}
            SelectedDisabledItem {}
        }
    }
}

#[component]
fn SegmentedControlItemBasic() -> Element {
    let mut view = use_signal(|| "board".to_owned());
    rsx! {
        h2 { id: "segmented-control-item-basic", "SegmentedControlItem — Basic" }
        SegmentedControl { label: "View mode", value: view(), on_change: move |next| view.set(next),
            SegmentedControlItem { value: "board", label: "Board" }
            SegmentedControlItem { value: "list", label: "List" }
            SegmentedControlItem { value: "timeline", label: "Timeline" }
        }
    }
}

#[component]
fn SegmentedControlItemShowcase() -> Element {
    let mut view = use_signal(|| "board".to_owned());
    rsx! {
        h2 { id: "segmented-control-item-showcase", "SegmentedControlItem" }
        Center {
            SegmentedControl { label: "View mode", value: view(), on_change: move |next| view.set(next),
                SegmentedControlItem { value: "board", label: "Board", icon: view_icon("viewColumns") }
                SegmentedControlItem { value: "list", label: "List", icon: view_icon("menu") }
                SegmentedControlItem { value: "timeline", label: "Timeline", icon: view_icon("calendar") }
                SegmentedControlItem { value: "chart", label: "Chart", icon: view_icon("arrowsUpDown"), is_disabled: true }
            }
        }
    }
}

fn view_icon(name: &'static str) -> Element {
    rsx! { Icon { icon: name, style: "--_icon-width:100%;--_icon-height:100%;" } }
}

#[component]
fn SelectedDisabledItem() -> Element {
    let mut view = use_signal(|| "chart".to_owned());
    rsx! {
        h3 { "Selected disabled item" }
        SegmentedControl { label: "Saved view mode", value: view(), on_change: move |next| view.set(next),
            SegmentedControlItem { value: "board", label: "Board" }
            SegmentedControlItem { value: "chart", label: "Chart", is_disabled: true }
            SegmentedControlItem { value: "list", label: "List" }
        }
    }
}
