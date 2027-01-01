use dioxus::prelude::*;

use astryx_dioxus::{
    Card, ElementSize, Heading, HeadingLevel, SegmentedControl, SegmentedControlItem,
    SegmentedControlLayout, SizeValue, SpacingStep, Text, TextColor, VStack,
};

#[component]
pub(super) fn SegmentedControlExamples() -> Element {
    let mut board = use_signal(|| "board".to_owned());
    rsx! {
        section { id: "segmented-control-examples",
            SegmentedControlShowcase {}
            SegmentedControlDisabledItem {}
            SegmentedControlFillLayout {}
            SegmentedControlIconOnly {}
            SegmentedControlWithIcons {}
            NarrowCard {}
            SelectionMotionExample {}
            h3 { "Disabled group" }
            SegmentedControl { label: "Archived workspace view", value: "grid", on_change: |_| {},
                is_disabled: true, disabled_message: "Views cannot be changed in an archived workspace.",
                SegmentedControlItem { value: "grid", label: "Grid" }
                SegmentedControlItem { value: "list", label: "List" }
            }
            div { dir: "rtl", style: "max-width:320px",
                SegmentedControl { label: "Board views", value: board(), on_change: move |next| board.set(next), layout: SegmentedControlLayout::Fill,
                    SegmentedControlItem { value: "board", label: "Board" }
                    SegmentedControlItem { value: "chart", label: "Chart", is_disabled: true }
                    SegmentedControlItem { value: "timeline", label: "Timeline", is_label_hidden: true, icon: rsx! { "▦" } }
                    SegmentedControlItem { value: "list", label: "List", onclick: move |event: MouseEvent| event.prevent_default() }
                }
            }
            button { id: "segmented-control-reset-board", r#type: "button",
                onclick: move |_| board.set("board".to_owned()), "Reset board view"
            }
        }
    }
}

#[component]
fn SegmentedControlShowcase() -> Element {
    let mut value = use_signal(|| "grid".to_owned());
    rsx! {
        h2 { id: "segmented-control-showcase", "SegmentedControl" }
        SegmentedControl { label: "View mode", value: value(), on_change: move |next| value.set(next),
            SegmentedControlItem { value: "grid", label: "Grid" }
            SegmentedControlItem { value: "list", label: "List" }
            SegmentedControlItem { value: "table", label: "Table" }
        }
    }
}

#[component]
fn SegmentedControlDisabledItem() -> Element {
    let mut value = use_signal(|| "hourly".to_owned());
    rsx! {
        h3 { id: "segmented-control-disabled-item", "SegmentedControl — Disabled Item" }
        SegmentedControl { label: "Data granularity", value: value(), on_change: move |next| value.set(next),
            SegmentedControlItem { value: "hourly", label: "Hourly" }
            SegmentedControlItem { value: "daily", label: "Daily" }
            SegmentedControlItem { value: "weekly", label: "Weekly", is_disabled: true }
        }
    }
}

#[component]
fn SegmentedControlFillLayout() -> Element {
    let mut value = use_signal(|| "weekly".to_owned());
    rsx! {
        h3 { id: "segmented-control-fill-layout", "SegmentedControl — Fill Layout" }
        div { style: "inline-size:400px;max-inline-size:100%",
            SegmentedControl { label: "Time range", value: value(), on_change: move |next| value.set(next), layout: SegmentedControlLayout::Fill,
                SegmentedControlItem { value: "daily", label: "Daily" }
                SegmentedControlItem { value: "weekly", label: "Weekly" }
                SegmentedControlItem { value: "monthly", label: "Monthly" }
            }
        }
    }
}

#[component]
fn SegmentedControlIconOnly() -> Element {
    let mut value = use_signal(|| "grid".to_owned());
    rsx! {
        h3 { id: "segmented-control-icon-only", "SegmentedControl — Icon Only" }
        SegmentedControl { label: "View mode", value: value(), on_change: move |next| value.set(next), size: ElementSize::Small,
            SegmentedControlItem { value: "grid", label: "Grid", icon: rsx! { GridIcon {} }, is_label_hidden: true }
            SegmentedControlItem { value: "list", label: "List", icon: rsx! { ListIcon {} }, is_label_hidden: true }
        }
    }
}

#[component]
fn SegmentedControlWithIcons() -> Element {
    let mut value = use_signal(|| "grid".to_owned());
    rsx! {
        h3 { id: "segmented-control-with-icons", "SegmentedControl — With Icons" }
        SegmentedControl { label: "View mode", value: value(), on_change: move |next| value.set(next),
            SegmentedControlItem { value: "grid", label: "Grid", icon: rsx! { GridIcon {} } }
            SegmentedControlItem { value: "list", label: "List", icon: rsx! { ListIcon {} } }
            SegmentedControlItem { value: "table", label: "Table", icon: rsx! { TableIcon {} } }
        }
    }
}

#[component]
fn NarrowCard() -> Element {
    let mut value = use_signal(|| "overview".to_owned());
    let summary = match value.read().as_str() {
        "activity" => "18 updates since Monday.",
        "members" => "12 members, 3 pending invites.",
        "billing" => "Next invoice on October 1.",
        _ => "4 projects, 2 due this week.",
    };
    rsx! {
        h3 { id: "segmented-control-narrow-card", "In a narrow card" }
        div { style: "inline-size:264px;max-inline-size:100%",
            Card { max_width: SizeValue::from(480),
                VStack { gap: SpacingStep::Three,
                    Heading { level: HeadingLevel::Three, "Team workspace" }
                    SegmentedControl { label: "Workspace view", value: value(), on_change: move |next| value.set(next),
                        SegmentedControlItem { value: "overview", label: "Overview" }
                        SegmentedControlItem { value: "activity", label: "Activity" }
                        SegmentedControlItem { value: "members", label: "Members" }
                        SegmentedControlItem { value: "billing", label: "Billing" }
                    }
                    Text { color: TextColor::SECONDARY, "{summary}" }
                }
            }
        }
    }
}

#[component]
fn SelectionMotionExample() -> Element {
    let mut value = use_signal(|| "grid".to_owned());
    let mut is_shown = use_signal(|| true);
    let mut should_accept = use_signal(|| true);
    rsx! {
        h3 { "SegmentedControl — Selection motion and caller ownership" }
        div { id: "segmented-motion-example", style: "padding:var(--spacing-6);",
            if is_shown() {
                SegmentedControl { label: "Selection motion", value: value(),
                    on_change: move |next| { if should_accept() { value.set(next); } },
                    SegmentedControlItem { value: "grid", label: "Grid" }
                    SegmentedControlItem { value: "list", label: "List" }
                    SegmentedControlItem { value: "table", label: "Table" }
                }
            }
            button { id: "segmented-motion-accept", "aria-pressed": should_accept().to_string(),
                onclick: move |_| should_accept.toggle(), "Accept requested changes" }
            button { id: "segmented-motion-value", onclick: move |_| {
                value.set(if value() == "grid" { "list".to_owned() } else { "grid".to_owned() });
            }, "Change caller selection" }
            button { id: "segmented-motion-mount", onclick: move |_| is_shown.toggle(), "Mount or remove selection" }
        }
    }
}

#[component]
fn GridIcon() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
            rect { x: "3", y: "3", width: "7", height: "7", rx: "1" }
            rect { x: "14", y: "3", width: "7", height: "7", rx: "1" }
            rect { x: "3", y: "14", width: "7", height: "7", rx: "1" }
            rect { x: "14", y: "14", width: "7", height: "7", rx: "1" }
        }
    }
}

#[component]
fn ListIcon() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
            path { d: "M9 6h11M9 12h11M9 18h11" }
            circle { cx: "5", cy: "6", r: "1", fill: "currentColor" }
            circle { cx: "5", cy: "12", r: "1", fill: "currentColor" }
            circle { cx: "5", cy: "18", r: "1", fill: "currentColor" }
        }
    }
}

#[component]
fn TableIcon() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
            rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
            path { d: "M3 9h18M3 15h18M9 3v18" }
        }
    }
}
