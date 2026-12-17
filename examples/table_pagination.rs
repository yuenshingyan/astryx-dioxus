//! Isolated compiled Table pagination slot, controls and caller state.
use dioxus::prelude::*;

use astryx_dioxus::STYLES;

#[path = "showcase/use_table_pagination.rs"]
mod showcase;
use showcase::TablePaginationExamples;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_mounted = use_signal(|| true);
    rsx! {
        style { "{STYLES}" }
        main { style: "padding:24px",
            button { id: "pagination-owner-toggle", onclick: move |_| is_mounted.toggle(), "Toggle hook owner" }
            if is_mounted() { TablePaginationExamples { has_diagnostics: true } }
        }
    }
}
