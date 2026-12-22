//! Frozen percentage basis during pointer ownership, for both public entry points.
use dioxus::prelude::*;

use astryx_dioxus::{
    ResizableOptions, ResizeHandleWithOptions, STYLES, UseResizableSingleConfig, percent, pixel,
    use_resizable, use_resizable_single,
};

fn main() {
    dioxus::launch(App);
}

fn sizing(id: &str) -> ResizableOptions {
    ResizableOptions {
        default_size: pixel(400.0),
        min_size: percent(10.0, None),
        max_size: Some(percent(80.0, None)),
        basis_id: Some(id.to_owned()),
        ..ResizableOptions::default()
    }
}

#[component]
fn App() -> Element {
    rsx! { style { "{STYLES}" } main { LegacyCase {} ConfiguredCase {} } }
}

#[component]
fn LegacyCase() -> Element {
    let region = use_resizable(sizing("legacy-basis"));
    let size = region.size();
    rsx! {
        div { id: "legacy-basis", style: "width:1000px;height:20px", "Legacy basis" }
        BasisProbe { id: "legacy-basis", name: "legacy-peer" }
        output { id: "legacy-value", "{size}" }
        div { style: "display:flex;height:120px;width:1100px",
            div { id: "legacy-pane", style: "width:{size}px;height:120px;flex:none", "Legacy pane" }
            ResizeHandleWithOptions { resizable: region, controls: "legacy-pane", label: "Legacy frozen basis" }
        }
    }
}

#[component]
fn ConfiguredCase() -> Element {
    let mut has_handle = use_signal(|| true);
    let mut events = use_signal(Vec::<String>::new);
    let callback =
        use_callback(move |size: f64| events.with_mut(|events| events.push(size.to_string())));
    let region = use_resizable_single(
        UseResizableSingleConfig::new(sizing("configured-basis"))
            .with_auto_save_id("gesture-basis")
            .with_on_size_change(callback),
    );
    let size = region.size();
    let trace = events.read().join("|");
    rsx! {
        div { id: "configured-basis", style: "width:1000px;height:20px", "Configured basis" }
        BasisProbe { id: "configured-basis", name: "configured-peer" }
        output { id: "configured-value", "{size}" }
        output { id: "configured-events", "{trace}" }
        button { id: "remove-gesture-handle", onclick: move |_| has_handle.set(false), "Remove captured handle" }
        div { style: "display:flex;height:120px;width:1100px",
            div { id: "configured-pane", style: "width:{size}px;height:120px;flex:none", "Configured pane" }
            if has_handle() { ResizeHandleWithOptions { resizable: region, controls: "configured-pane", label: "Configured frozen basis" } }
        }
    }
}

#[component]
fn BasisProbe(id: &'static str, name: &'static str) -> Element {
    let region = use_resizable(ResizableOptions {
        min_size: percent(100.0, None),
        max_size: Some(percent(100.0, None)),
        basis_id: Some(id.to_owned()),
        ..ResizableOptions::default()
    });
    let size = region.size();
    rsx! { output { id: name, "{size}" } }
}
