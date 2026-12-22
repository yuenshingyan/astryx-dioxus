//! Source sizing validation and unbounded maximum verification.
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
        main {
            UnboundedSizing {}
            InvalidSizing {}
            RoundedSizing {}
            FractionalPixels {}
        }
    }
}

#[component]
fn UnboundedSizing() -> Element {
    let region = use_resizable(ResizableOptions {
        max_size: Some(pixel(f64::INFINITY)),
        ..ResizableOptions::default()
    });
    let value = region.size();
    rsx! {
        div { id: "unbounded-pane", style: "width:{value}px;height:20px", "Pane" }
        output { id: "unbounded-value", "{value}" }
        button { id: "select-large", onclick: move |_| region.resize(1400.0), "Select 1400 pixels" }
        ResizeHandleWithOptions { resizable: region, controls: "unbounded-pane", label: "Unbounded sizing" }
    }
}

#[component]
fn InvalidSizing() -> Element {
    let region = use_resizable(ResizableOptions {
        default_size: percent(101.0, None),
        min_size: pixel(f64::NAN),
        max_size: Some(pixel(f64::NEG_INFINITY)),
        ..ResizableOptions::default()
    });
    let value = region.size();
    rsx! {
        output { id: "invalid-value", "{value}" }
        ResizeHandleWithOptions { resizable: region, label: "Invalid sizing fallback" }
    }
}

#[component]
fn RoundedSizing() -> Element {
    let region = use_resizable(ResizableOptions {
        min_size: percent(10.0, None),
        max_size: Some(percent(10.0, None)),
        basis_id: Some("rounding-basis".to_owned()),
        ..ResizableOptions::default()
    });
    let value = region.size();
    rsx! {
        div { id: "rounding-basis", style: "width:333px;height:20px", "Basis" }
        output { id: "rounded-value", "{value}" }
    }
}

#[component]
fn FractionalPixels() -> Element {
    let region = use_resizable(ResizableOptions {
        default_size: pixel(172.5),
        ..ResizableOptions::default()
    });
    let value = region.size();
    rsx! { div { id: "fractional-pane", style: "width:{value}px;height:20px", "Fractional pixels" } }
}
