//! Compiled source recipe, marker matrix and controlled row-status lifecycle.
use dioxus::prelude::*;

use astryx_dioxus::{STYLES, Theme, ThemeMode, ThemeName};

#[path = "showcase/use_table_row_status.rs"]
mod showcase;
use showcase::TableRowStatusTable;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_mounted = use_signal(|| true);
    let mut is_dark = use_signal(|| false);
    rsx! {
        style { "{STYLES}" }
        main { style: "padding:24px",
            button { id: "row-status-owner", onclick: move |_| is_mounted.toggle(), "Toggle hook owner" }
            button { id: "row-status-mode", onclick: move |_| is_dark.toggle(), "Toggle Core mode" }
            Theme { theme: ThemeName::CORE, mode: if is_dark() { ThemeMode::Dark } else { ThemeMode::Light },
                if is_mounted() { TableRowStatusTable { has_diagnostics: true } }
            }
        }
    }
}
