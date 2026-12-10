use dioxus::prelude::*;

use astryx_dioxus::{
    Layout, LayoutContent, LayoutHeight, LayoutPanel, ResizableOptions, ResizableRegion,
    ResizeDirection, ResizeHandleWithOptions, ResizePercentLimit, percent, pixel, use_resizable,
};

#[component]
pub(super) fn UseResizableExamples() -> Element {
    rsx! {
        section { id: "use-resizable-examples",
            h2 { "useResizable" }
            ResizableShowcase {}
            PercentBounds {}
            VerticalBasis {}
            ViewportBasis {}
        }
    }
}

#[component]
fn ResizableShowcase() -> Element {
    let sidebar = use_resizable(ResizableOptions {
        default_size: "200px".parse().unwrap_or(pixel(200.0)),
        min_size: 120.into(),
        max_size: Some(pixel(400.0)),
        ..ResizableOptions::default()
    });
    rsx! {
        h3 { "Resizable — Layout" }
        Layout { height: LayoutHeight::Auto,
            start: rsx! {
                LayoutPanel { id: "resizable-layout-sidebar", resizable: sidebar, "Sidebar" }
                ResizeHandleWithOptions { resizable: sidebar, controls: "resizable-layout-sidebar",
                    label: "Resize Layout sidebar", has_divider: true }
            },
            LayoutContent { "Drag or use the arrow keys to resize the sidebar." }
        }
    }
}

#[component]
fn PercentBounds() -> Element {
    let mut width = use_signal(|| 500_u32);
    let mut is_visible = use_signal(|| false);
    let mut is_replaced = use_signal(|| false);
    let mut is_attached = use_signal(|| true);
    let sizing = ResizableOptions {
        basis_id: Some("resizable-content-basis".into()),
        ..ResizableOptions::default()
    };
    let initial = use_resizable(ResizableOptions {
        default_size: percent(40.0, Some(ResizePercentLimit::Floor(333.0))),
        ..sizing.clone()
    });
    let floor = use_resizable(ResizableOptions {
        default_size: pixel(200.0),
        min_size: percent(40.0, Some(ResizePercentLimit::Floor(333.0))),
        ..sizing.clone()
    });
    let ceiling = use_resizable(ResizableOptions {
        default_size: pixel(500.0),
        min_size: pixel(10.0),
        max_size: Some(percent(10.0, Some(ResizePercentLimit::Ceiling(400.0)))),
        ..sizing
    });
    let display = if is_visible() { "block" } else { "none" };
    let style = format!(
        "display:{display};box-sizing:content-box;inline-size:{}px;block-size:12px;padding:10px;border:2px solid currentColor",
        width()
    );
    rsx! {
        h3 { "One-time percentage default and live bounds" }
        button { id: "resizable-basis-visibility", onclick: move |_| is_visible.toggle(), "Show or hide basis" }
        button { id: "resizable-basis-wide", onclick: move |_| width.set(1000), "Widen basis" }
        button { id: "resizable-basis-replace", onclick: move |_| { width.set(750); is_replaced.toggle(); }, "Replace basis node" }
        button { id: "resizable-basis-detach", onclick: move |_| is_attached.toggle(), "Remove or attach basis" }
        button { id: "resizable-basis-ceiling", onclick: move |_| width.set(5000), "Widen past the ceiling" }
        div { style: "overflow:auto;max-inline-size:100%",
            if is_attached() {
                if is_replaced() {
                    section { id: "resizable-content-basis", style: style.clone(), "Sizing container" }
                } else {
                    div { id: "resizable-content-basis", style, "Sizing container" }
                }
            }
        }
        div { style: "overflow:auto;max-inline-size:100%",
            RegionRow { region: initial, id: "resizable-initial-percent", label: "One-time percentage default" }
            RegionRow { region: floor, id: "resizable-live-floor", label: "Live percentage floor" }
            RegionRow { region: ceiling, id: "resizable-live-ceiling", label: "Live percentage ceiling" }
        }
    }
}

#[component]
fn RegionRow(region: ResizableRegion, id: &'static str, label: &'static str) -> Element {
    let size = region.size();
    rsx! {
        div { style: "display:flex;align-items:stretch",
            div { id, style: "flex:none;overflow:hidden;inline-size:{size}px", "{label}" }
            ResizeHandleWithOptions { resizable: region, controls: id, label, has_divider: true }
        }
    }
}

#[component]
fn VerticalBasis() -> Element {
    let inline = use_resizable(ResizableOptions {
        basis_id: Some("resizable-vertical-basis".into()),
        default_size: "25%".parse().unwrap_or(pixel(20.0)),
        min_size: pixel(10.0),
        ..ResizableOptions::default()
    });
    let region = use_resizable(ResizableOptions {
        basis_id: Some("resizable-vertical-basis".into()),
        direction: ResizeDirection::Vertical,
        default_size: "25%".parse().unwrap_or(pixel(125.0)),
        ..ResizableOptions::default()
    });
    let size = region.size();
    rsx! {
        h3 { "Vertical — logical block basis" }
        RegionRow { region: inline, id: "resizable-logical-inline-region", label: "Logical inline basis" }
        div { id: "resizable-vertical-basis",
            style: "writing-mode:vertical-rl;box-sizing:content-box;inline-size:80px;block-size:500px;padding:8px",
            "Basis with vertical writing mode"
        }
        div { id: "resizable-vertical-region", style: "overflow:hidden;block-size:{size}px", "Details" }
        ResizeHandleWithOptions { direction: ResizeDirection::Vertical, resizable: region,
            controls: "resizable-vertical-region", label: "Resize block-axis region", has_divider: true }
    }
}

#[component]
fn ViewportBasis() -> Element {
    let region = use_resizable(ResizableOptions {
        default_size: "10%".parse().unwrap_or(pixel(120.0)),
        ..ResizableOptions::default()
    });
    rsx! {
        h3 { "Viewport basis" }
        RegionRow { region, id: "resizable-viewport-region", label: "Resize viewport-based region" }
    }
}
