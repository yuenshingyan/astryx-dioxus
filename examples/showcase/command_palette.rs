use dioxus::prelude::*;

use astryx_dioxus::{
    Button, CommandPalette, CommandPaletteFooter, CommandPaletteOption, Kbd, SizeValue, Text,
    TextType,
};

fn options() -> Vec<CommandPaletteOption> {
    [
        ("home", "Home"),
        ("settings", "Settings"),
        ("profile", "Profile"),
        ("dashboard", "Dashboard"),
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
pub(super) fn CommandPaletteExamples() -> Element {
    let mut open = use_signal(|| false);
    let mut selected = use_signal(String::new);
    rsx! {
        section { id: "command-palette-examples",
            h2 { "Command Palette" }
            CommandPalette { is_inline: true, is_open: true, on_open_change: |_| {}, options: options(), on_select: move |value| selected.set(value) }
            Button { id: "command-palette-trigger", label: "Open command palette", onclick: move |_| open.set(true) }
            CommandPalette { is_open: open(), on_open_change: move |next| open.set(next), options: options(), on_select: move |value| selected.set(value) }
            output { "{selected()}" }
            CustomFooter {}
            CustomDimensions {}
        }
    }
}

#[component]
fn CustomDimensions() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        section { id: "command-palette-custom-dimensions",
            h3 { "Custom dialog dimensions" }
            Button {
                id: "command-palette-custom-dimensions-trigger",
                label: "Find project files",
                onclick: move |_| is_open.set(true),
            }
            CommandPalette {
                is_open: is_open(),
                on_open_change: move |next| is_open.set(next),
                options: options(),
                on_select: |_| {},
                label: "Find project files",
                width: SizeValue::from("min(92vw, 52rem)"),
                max_height: SizeValue::from("calc(100dvh - 5rem)"),
            }
        }
    }
}

#[component]
fn CustomFooter() -> Element {
    rsx! {
        section { id: "command-palette-custom-footer",
            h3 { "CommandPalette — Custom Footer" }
            CommandPalette { is_inline: true, is_open: true, on_open_change: |_| {},
                options: options().into_iter().take(2).collect::<Vec<_>>(), on_select: |_| {},
                footer: rsx! { CommandPaletteFooter {
                    Text { text_type: TextType::SUPPORTING,
                        "Pro tip: use "
                        Kbd { keys: "mod+k" }
                        " to open anywhere"
                    }
                } },
            }
        }
    }
}
