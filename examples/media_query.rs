//! Isolated media-query consumers for missing-API and lifecycle verification.
use dioxus::prelude::*;

use astryx_dioxus::STYLES;

#[path = "showcase/use_media_query.rs"]
mod use_media_query;

use use_media_query::UseMediaQueryExamples;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        main { UseMediaQueryExamples {} }
    }
}
