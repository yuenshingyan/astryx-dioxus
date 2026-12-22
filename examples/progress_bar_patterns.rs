//! The existing ProgressBar showcase recipes without unrelated live timers.
use dioxus::prelude::*;

use astryx_dioxus::STYLES;

use self::progress_bar::ProgressBarExamples;

#[path = "showcase/progress_bar.rs"]
mod progress_bar;

const FIGTREE: Asset = asset!("/assets/fonts/Figtree-latin.woff2");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        document::Style { "@font-face {{font-family:Figtree;src:url('{FIGTREE}') format('woff2');font-style:normal;font-weight:300 900;font-display:swap;}}" }
        document::Style { "
            body {{ font-family: Figtree, system-ui, sans-serif; margin: 0; background: #f8f4ed; }}
            main {{ max-width: 56rem; margin: 3rem auto; padding: 1.5rem; }}
            section {{ margin-block: 2rem; }}
            .showcase-row {{ display: flex; flex-wrap: wrap; align-items: center; gap: 1rem; }}
        " }
        main { "data-astryx-theme": "astryx", ProgressBarExamples {} }
    }
}
