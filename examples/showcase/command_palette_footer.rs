use dioxus::prelude::*;

use astryx_dioxus::{
    CommandPalette, CommandPaletteFooter, CommandPaletteOption, Text, TextColor, TextType,
};

fn commands() -> Vec<CommandPaletteOption> {
    [
        ("new-file", "New File"),
        ("open-recent", "Open Recent"),
        ("save-all", "Save All"),
    ]
    .into_iter()
    .map(|(value, label)| CommandPaletteOption {
        value: value.into(),
        label: label.into(),
    })
    .collect()
}

#[component]
pub(super) fn CommandPaletteFooterExamples() -> Element {
    rsx! {
        section { id: "command-palette-footer-examples", "data-astryx-theme": "neutral",
            h2 { "CommandPaletteFooter" }
            h3 { "CommandPaletteFooter — Basic" }
            CommandPalette {
                is_open: true,
                is_inline: true,
                on_open_change: |_| {},
                options: commands(),
                on_select: |_| {},
                footer: rsx! { CommandPaletteFooter { id: "command-footer-default" } },
            }
            h3 { "Command Palette Footer" }
            CommandPalette {
                is_open: true,
                is_inline: true,
                on_open_change: |_| {},
                options: commands(),
                on_select: |_| {},
                footer: rsx! {
                    CommandPaletteFooter { id: "command-footer-custom",
                        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                            "Tip: Press ⌘K anywhere to open the command palette"
                        }
                    }
                },
            }
        }
    }
}
