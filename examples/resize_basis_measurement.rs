//! Resizable-owned content-box, logical-axis and observer-lifetime verification.
use dioxus::prelude::*;

use astryx_dioxus::{
    ResizableOptions, ResizeDirection, ResizeHandleWithOptions, STYLES, percent, pixel,
    use_resizable,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_mounted = use_signal(|| true);
    rsx! {
        style { "{STYLES}" }
        button { id: "toggle-owner", onclick: move |_| is_mounted.toggle(), "Toggle measurement owners" }
        if is_mounted() { Measurements {} }
    }
}

#[component]
fn Measurements() -> Element {
    rsx! {
        main { id: "measurement-owners",
            div { id: "basis-content", style: "width:160px;height:80px;padding:10px 20px;border:3px solid;box-sizing:content-box", "Content box" }
            MeasuredValue { name: "content-inline", basis_id: "basis-content", direction: ResizeDirection::Horizontal }
            MeasuredValue { name: "content-block", basis_id: "basis-content", direction: ResizeDirection::Vertical }
            div { id: "basis-border", style: "width:220px;height:120px;padding:10px 20px;border:3px solid;box-sizing:border-box", "Border box" }
            MeasuredValue { name: "border-inline", basis_id: "basis-border", direction: ResizeDirection::Horizontal }
            MeasuredValue { name: "border-block", basis_id: "basis-border", direction: ResizeDirection::Vertical }
            div { id: "basis-logical", style: "writing-mode:vertical-rl;width:250px;height:40px;padding:6px 10px;border:3px solid;box-sizing:content-box", "Logical axes" }
            MeasuredValue { name: "logical-inline", basis_id: "basis-logical", direction: ResizeDirection::Horizontal }
            MeasuredValue { name: "logical-block", basis_id: "basis-logical", direction: ResizeDirection::Vertical }
            MeasuredValue { name: "viewport-inline", direction: ResizeDirection::Horizontal }
            MeasuredValue { name: "viewport-block", direction: ResizeDirection::Vertical }
            MeasuredValue { name: "external", basis_id: "external-basis", direction: ResizeDirection::Horizontal }
            OneTimeDefault {}
            LogicalBlockHandle {}
        }
    }
}

#[component]
fn MeasuredValue(
    name: &'static str,
    direction: ResizeDirection,
    #[props(default, into)] basis_id: Option<String>,
) -> Element {
    let share = if basis_id.is_some() { 50.0 } else { 10.0 };
    let region = use_resizable(ResizableOptions {
        direction,
        default_size: pixel(0.0),
        min_size: percent(share, None),
        max_size: Some(percent(share, None)),
        basis_id,
        ..ResizableOptions::default()
    });
    let value = region.size();
    rsx! { output { id: name, "{value}" } }
}

#[component]
fn OneTimeDefault() -> Element {
    let region = use_resizable(ResizableOptions {
        default_size: percent(50.0, None),
        min_size: pixel(0.0),
        basis_id: Some("basis-content".to_owned()),
        ..ResizableOptions::default()
    });
    let value = region.size();
    rsx! {
        output { id: "one-time", "{value}" }
        button { id: "select-size", onclick: move |_| region.resize(93.0), "Select 93 pixels" }
    }
}

#[component]
fn LogicalBlockHandle() -> Element {
    let region = use_resizable(ResizableOptions {
        direction: ResizeDirection::Vertical,
        default_size: percent(50.0, None),
        min_size: percent(50.0, None),
        max_size: Some(pixel(400.0)),
        basis_id: Some("basis-logical".to_owned()),
        ..ResizableOptions::default()
    });
    let value = region.size();
    rsx! {
        div { id: "logical-block-pane", style: "writing-mode:vertical-rl;block-size:{value}px;inline-size:20px", "Pane" }
        ResizeHandleWithOptions {
            label: "Resize logical block", controls: "logical-block-pane",
            resizable: region, direction: ResizeDirection::Vertical,
        }
    }
}
