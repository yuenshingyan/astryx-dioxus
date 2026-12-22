//! Temporary-basis paint and committed selection verification.
use dioxus::prelude::*;

use astryx_dioxus::{
    ResizableOptions, ResizeHandleWithOptions, STYLES, percent, pixel, use_resizable,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        style { "{STYLES}" }
        main { BoundedChoice {} LateDefault {} ExplicitChoice {} }
    }
}

#[component]
fn BoundedChoice() -> Element {
    let region = use_resizable(ResizableOptions {
        default_size: pixel(250.0),
        min_size: percent(25.0, None),
        max_size: Some(percent(50.0, None)),
        basis_id: Some("selection-basis".into()),
        ..ResizableOptions::default()
    });
    let size = region.size();
    rsx! {
        div { id: "selection-basis", style: "width:600px;height:20px", "Basis" }
        div { id: "selected-pane", style: "width:{size}px;height:20px", "Pane" }
        output { id: "selected-value", "{size}" }
        ResizeHandleWithOptions { resizable: region, controls: "selected-pane", label: "Selected region" }
    }
}

#[component]
fn LateDefault() -> Element {
    let mut is_attached = use_signal(|| false);
    let mut initial_percent = use_signal(|| 50.0);
    let region = use_resizable(ResizableOptions {
        default_size: percent(initial_percent(), None),
        min_size: pixel(0.0),
        basis_id: Some("late-default-basis".into()),
        collapsible: true,
        ..ResizableOptions::default()
    });
    let size = region.size();
    rsx! {
        if is_attached() { div { id: "late-default-basis", style: "width:333px;height:20px", "Late basis" } }
        output { id: "late-default-value", "{size}" }
        button { id: "default-forty", onclick: move |_| initial_percent.set(40.0), "Default forty percent" }
        button { id: "default-eighty", onclick: move |_| initial_percent.set(80.0), "Default eighty percent" }
        button { id: "collapse-pending", onclick: move |_| region.collapse(), "Collapse pending region" }
        button { id: "attach-default", onclick: move |_| is_attached.set(true), "Attach default basis" }
        button { id: "expand-pending", onclick: move |_| region.expand(), "Expand region" }
    }
}

#[component]
fn ExplicitChoice() -> Element {
    let mut is_attached = use_signal(|| false);
    let region = use_resizable(ResizableOptions {
        default_size: percent(50.0, None),
        min_size: pixel(0.0),
        basis_id: Some("late-user-basis".into()),
        ..ResizableOptions::default()
    });
    let size = region.size();
    rsx! {
        if is_attached() { div { id: "late-user-basis", style: "width:333px;height:20px", "User basis" } }
        output { id: "explicit-value", "{size}" }
        button { id: "choose-before-measurement", onclick: move |_| region.resize(93.0), "Select ninety-three pixels" }
        button { id: "attach-user", onclick: move |_| is_attached.set(true), "Attach user basis" }
    }
}
