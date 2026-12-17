//! Compiled public CSS-only hook and its live-options/lifetime probes.
use dioxus::prelude::*;

use astryx_dioxus::STYLES;

#[path = "showcase/use_container_reveal.rs"]
mod showcase;
use showcase::UseContainerRevealExamples;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        style { "{STYLES}" }
        main { style: "padding:24px", UseContainerRevealExamples { has_diagnostics: true } }
    }
}
