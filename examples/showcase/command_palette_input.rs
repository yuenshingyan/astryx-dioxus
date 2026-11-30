use dioxus::prelude::*;

use astryx_dioxus::{Button, CommandPalette, CommandPaletteInput, CommandPaletteOption, Kbd};

const CUSTOM_PLACEHOLDER: &str = "Search commands, files, or actions...";

fn commands() -> Vec<CommandPaletteOption> {
    [
        ("home", "Home"),
        ("settings", "Settings"),
        ("profile", "Profile"),
        ("help", "Help"),
    ]
    .into_iter()
    .map(|(value, label)| CommandPaletteOption {
        value: value.into(),
        label: label.into(),
    })
    .collect()
}

#[component]
pub(super) fn CommandPaletteInputExamples() -> Element {
    rsx! {
        section { id: "command-palette-input-examples",
            h2 { "CommandPaletteInput" }
            PaletteInputExample { id: "command-palette-showcase-query" }
            section { id: "command-palette-input-end-content",
                h3 { "CommandPaletteInput — With End Content" }
                PaletteInputExample { id: "command-palette-end-content-query" }
            }
            StandaloneInput {}
            ControlledPaletteInput {}
        }
    }
}

#[component]
fn PaletteInputExample(id: String) -> Element {
    rsx! {
        CommandPalette { is_inline: true, is_open: true, options: commands(), on_open_change: |_| {}, on_select: |_| {},
            input: rsx! { CommandPaletteInput { id, placeholder: CUSTOM_PLACEHOLDER,
                end_content: rsx! { Kbd { keys: "mod+k" } },
            } },
        }
    }
}

#[component]
fn StandaloneInput() -> Element {
    let mut query = use_signal(String::new);
    let mut show_auto_focus = use_signal(|| false);
    rsx! {
        h3 { "Standalone search" }
        CommandPaletteInput { id: "command-query", value: query(), has_auto_focus: false,
            on_value_change: move |value| query.set(value),
        }
        output { id: "command-query-value", "{query}" }
        Button { id: "command-query-mount", label: "Show an autofocusing search field",
            onclick: move |_| show_auto_focus.set(true),
        }
        if show_auto_focus() {
            CommandPaletteInput { id: "command-query-autofocus", label: "Search files" }
        }
    }
}

#[component]
fn ControlledPaletteInput() -> Element {
    let mut query = use_signal(|| "Profile".to_owned());
    let mut is_busy = use_signal(|| false);
    rsx! {
        h3 { "Caller-controlled query and pending indicator" }
        Button { id: "command-query-busy", label: "Toggle pending indicator", onclick: move |_| is_busy.toggle() }
        CommandPalette { is_inline: true, is_open: true, is_busy: is_busy(), options: commands(), on_open_change: |_| {}, on_select: |_| {},
            input: rsx! { CommandPaletteInput { id: "command-query-controlled", label: "Custom command query", value: query(),
                on_value_change: move |value| query.set(value),
                end_content: rsx! { Kbd { keys: "mod+k" } },
            } },
        }
        output { id: "command-query-controlled-value", "{query}" }
    }
}
