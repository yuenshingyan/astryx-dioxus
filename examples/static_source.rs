//! Static source integration and owned Typeahead mount/remount diagnostics.
use dioxus::prelude::*;

use astryx_dioxus::STYLES;

#[path = "showcase/static_source.rs"]
mod recipe;

use recipe::StaticSourceExample;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut should_mount = use_signal(|| true);
    rsx! {
        document::Style { "{STYLES}" }
        button { id: "static-source-toggle", onclick: move |_| should_mount.toggle(), "Toggle source owner" }
        if should_mount() { StaticSourceExample {} }
    }
}
