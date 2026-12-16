//! Isolated compiled public-hook example, including explicit boundary probes.
use dioxus::prelude::*;

use astryx_dioxus::STYLES;

#[path = "showcase/use_indicator_focus_ring.rs"]
mod showcase;
use showcase::UseIndicatorFocusRingExamples;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        style { "{STYLES}" }
        main { style: "padding:24px", UseIndicatorFocusRingExamples { has_diagnostics: true } }
    }
}
