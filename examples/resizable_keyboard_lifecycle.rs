//! Keyboard gesture completion and callback/write ordering.
use dioxus::prelude::*;

use astryx_dioxus::{
    ResizableOptions, ResizeHandleWithOptions, STYLES, UseResizableSingleConfig, pixel,
    use_resizable, use_resizable_single,
};

fn main() {
    dioxus::launch(App);
}

fn callback_marker(name: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window()
        && let Ok(event) = web_sys::Event::new(name)
    {
        let _ = window.dispatch_event(&event);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = name;
}

#[component]
fn App() -> Element {
    rsx! {
        style { "{STYLES}" }
        main {
            KeyboardRegion { name: "snaps", options: ResizableOptions {
                default_size: pixel(300.0), min_size: pixel(0.0), max_size: Some(pixel(500.0)),
                snaps: vec![100.0, 200.0, 300.0], ..ResizableOptions::default()
            } }
            KeyboardRegion { name: "collapse", options: ResizableOptions {
                default_size: pixel(100.0), min_size: pixel(50.0), max_size: Some(pixel(500.0)),
                collapsible: true, collapse_threshold: 80.0, ..ResizableOptions::default()
            } }
            KeyboardRegion { name: "unbounded", options: ResizableOptions::default() }
            LegacyKeyboard {}
        }
    }
}

#[component]
fn KeyboardRegion(name: &'static str, options: ResizableOptions) -> Element {
    let mut events = use_signal(Vec::<String>::new);
    let sizes = use_callback(move |size: f64| {
        callback_marker("resizable-keyboard-size");
        events.with_mut(|events| events.push(format!("s:{size}")));
    });
    let collapse = use_callback(move |is_collapsed: bool| {
        callback_marker("resizable-keyboard-collapse");
        events.with_mut(|events| events.push(format!("c:{is_collapsed}")));
    });
    let region = use_resizable_single(
        UseResizableSingleConfig::new(options)
            .with_auto_save_id(format!("keyboard-{name}"))
            .with_on_size_change(sizes)
            .with_on_collapse_change(collapse),
    );
    let size = region.size();
    let is_collapsed = region.is_collapsed();
    let trace = events.read().join("|");
    rsx! {
        section {
            output { id: "{name}-value", "{size}" }
            output { id: "{name}-collapsed", "{is_collapsed}" }
            output { id: "{name}-events", "{trace}" }
            ResizeHandleWithOptions { resizable: region, label: "Keyboard {name}" }
        }
    }
}

#[component]
fn LegacyKeyboard() -> Element {
    let region = use_resizable(ResizableOptions {
        default_size: pixel(100.0),
        min_size: pixel(50.0),
        max_size: Some(pixel(500.0)),
        collapsible: true,
        collapse_threshold: 80.0,
        ..ResizableOptions::default()
    });
    let size = region.size();
    let is_collapsed = region.is_collapsed();
    rsx! {
        output { id: "legacy-keyboard-value", "{size}" }
        output { id: "legacy-keyboard-collapsed", "{is_collapsed}" }
        ResizeHandleWithOptions { resizable: region, label: "Keyboard legacy" }
    }
}
