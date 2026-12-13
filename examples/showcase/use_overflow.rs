use dioxus::prelude::*;

use astryx_dioxus::{UseOverflowOptions, use_overflow};

const ITEMS: [(&str, usize); 3] = [("Alpha", 48), ("Beta", 34), ("Gamma", 26)];

#[component]
fn MountedOverflow() -> Element {
    let mut container_width = use_signal(|| 82);
    let overflow = use_overflow(ITEMS.len(), UseOverflowOptions::default());
    rsx! {
        div { id: "rust-overflow-owner",
            button { id: "rust-overflow-grow", onclick: move |_| container_width.set(108), "Grow" }
            button { id: "rust-overflow-shrink", onclick: move |_| container_width.set(50), "Shrink" }
            output { id: "rust-overflow-count", "{overflow.visible_count}" }
            div { style: "position:relative;inline-size:{container_width}px",
                div { id: "rust-overflow-visible", style: "display:flex;inline-size:100%",
                    onmounted: overflow.container_ref,
                    for (index, (label, width)) in ITEMS.iter().enumerate().take(overflow.visible_count) {
                        span { key: "{index}", style: "flex:none;inline-size:{width}px;overflow:hidden", "{label}" }
                    }
                }
                div { id: "rust-overflow-measure", inert: true, "aria-hidden": "true",
                    style: "position:absolute;visibility:hidden;display:flex;inline-size:max-content",
                    onmounted: overflow.measure_ref,
                    for (index, (label, width)) in ITEMS.iter().enumerate() {
                        span { key: "{index}", style: "flex:none;inline-size:{width}px;overflow:hidden", "{label}" }
                    }
                }
            }
        }
    }
}

/// A coordinator fixture for the real Rust-to-WASM mount and cleanup path.
#[component]
pub fn UseOverflowExamples() -> Element {
    let mut is_mounted = use_signal(|| true);
    rsx! {
        section { id: "use-overflow-mounted-examples",
            h3 { "useOverflow — mounted single-row fixture" }
            button { id: "rust-overflow-toggle", onclick: move |_| is_mounted.set(!is_mounted()),
                "Mount/unmount overflow fixture"
            }
            if is_mounted() { MountedOverflow {} }
        }
    }
}
