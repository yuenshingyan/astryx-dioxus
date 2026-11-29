use dioxus::prelude::*;

use astryx_dioxus::{CommandPalette, CommandPaletteEmpty, Text, TextColor, TextType};

#[component]
pub(super) fn CommandPaletteEmptyExamples() -> Element {
    rsx! {
        section { id: "command-palette-empty-examples", "data-astryx-theme": "neutral",
            h2 { "CommandPaletteEmpty" }
            h3 { "CommandPaletteEmpty — Basic" }
            CommandPalette { is_open: true, is_inline: true, on_open_change: |_| {},
                options: vec![], on_select: |_| {}, input_label: "Search commands (basic empty example)",
                empty_bootstrap_text: rsx! {
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                        "No commands available. Add a command to get started."
                    }
                },
                empty_search_text: rsx! {
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                        "No commands match your search."
                    }
                },
            }
            h3 { "CommandPaletteEmpty" }
            CommandPalette { is_open: true, is_inline: true, on_open_change: |_| {},
                options: vec![], on_select: |_| {}, input_label: "Search commands (empty showcase)",
                empty_bootstrap_text: rsx! {
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                        "No commands available yet"
                    }
                },
            }
            h3 { "Long search term" }
            CommandPaletteEmpty { id: "command-palette-empty-wrap", style: "width:160px;box-sizing:border-box",
                Text { text_type: TextType::SUPPORTING, "No results for /workspace/projects/archive/quarterly/verylongunbrokenfilename" }
            }
        }
    }
}
