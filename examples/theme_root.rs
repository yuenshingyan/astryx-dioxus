//! Root and nested Theme lifecycle controls. No additional motion policy.

use dioxus::prelude::*;

use astryx_dioxus::{STYLES, Theme, ThemeMode, ThemeName};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_root_shown = use_signal(|| false);
    let mut is_nested_shown = use_signal(|| true);
    let mut root_theme = use_signal(|| ThemeName::CORE);
    let mut root_mode = use_signal(|| ThemeMode::System);
    let mut nested_theme = use_signal(|| ThemeName::NEUTRAL);
    let mut nested_mode = use_signal(|| ThemeMode::Dark);
    rsx! {
        style { "{STYLES}" }
        main {
            h1 { "Theme root lifecycle" }
            button { id: "toggle-root", onclick: move |_| is_root_shown.toggle(), "Mount or remove root Theme" }
            button { id: "root-core", onclick: move |_| root_theme.set(ThemeName::CORE), "Root Core" }
            button { id: "root-neutral", onclick: move |_| root_theme.set(ThemeName::NEUTRAL), "Root Neutral" }
            button { id: "root-system", onclick: move |_| root_mode.set(ThemeMode::System), "Root system mode" }
            button { id: "root-light", onclick: move |_| root_mode.set(ThemeMode::Light), "Root light mode" }
            button { id: "root-dark", onclick: move |_| root_mode.set(ThemeMode::Dark), "Root dark mode" }
            button { id: "toggle-nested", onclick: move |_| is_nested_shown.toggle(), "Mount or remove nested Theme" }
            button { id: "nested-core", onclick: move |_| nested_theme.set(ThemeName::CORE), "Nested Core" }
            button { id: "nested-neutral", onclick: move |_| nested_theme.set(ThemeName::NEUTRAL), "Nested Neutral" }
            button { id: "nested-light", onclick: move |_| nested_mode.set(ThemeMode::Light), "Nested light mode" }
            button { id: "nested-dark", onclick: move |_| nested_mode.set(ThemeMode::Dark), "Nested dark mode" }
            div { id: "root-region",
                if is_root_shown() {
                    Theme { theme: root_theme(), mode: root_mode(),
                        span { "Root-scoped content" }
                        if is_nested_shown() {
                            Theme { theme: nested_theme(), mode: nested_mode(),
                                span { id: "nested-content", "Nested-scoped content" }
                            }
                        }
                    }
                }
            }
            RootNameReadout {}
        }
    }
}

#[component]
fn RootNameReadout() -> Element {
    let name = ThemeName::use_theme_name().unwrap_or_default();
    rsx! { output { id: "outside-theme-name", "{name}" } }
}
