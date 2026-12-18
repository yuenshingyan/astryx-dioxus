//! Isolated Spinner showcase for paint/compositor and announcement verification.
use dioxus::prelude::*;

use astryx_dioxus::STYLES;

#[path = "showcase/spinner.rs"]
mod recipe;

use recipe::SpinnerExamples;

const FIGTREE: Asset = asset!("/assets/fonts/Figtree-latin.woff2");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        document::Style { "@font-face {{font-family:Figtree;src:url('{FIGTREE}') format('woff2');font-weight:300 900;}} body {{font-family:Figtree,sans-serif;margin:0}}" }
        main { SpinnerExamples {} }
    }
}
