use dioxus::prelude::*;

use astryx_dioxus::{CommandPaletteGroup, CommandPaletteItem, CommandPaletteList};

#[component]
fn Basic() -> Element {
    let mut selected = use_signal(String::new);
    let on_select = EventHandler::new(move |value| selected.set(value));
    rsx! {
        section { id: "command-palette-group-basic",
            h3 { "CommandPaletteGroup — Basic" }
            CommandPaletteList {
                CommandPaletteGroup { heading: "Navigation",
                    CommandPaletteItem { value: "home", on_select, "Go to Home" }
                    CommandPaletteItem { value: "dashboard", on_select, "Go to Dashboard" }
                }
                CommandPaletteGroup { heading: "Actions",
                    CommandPaletteItem { value: "new-file", on_select, "New File" }
                    CommandPaletteItem { value: "save-all", on_select, "Save All" }
                }
            }
            output { id: "command-palette-group-selection", "{selected()}" }
        }
    }
}

#[component]
fn ComposedShowcase() -> Element {
    let mut selected = use_signal(String::new);
    let on_select = EventHandler::new(move |value| selected.set(value));
    rsx! {
        section { id: "command-palette-group-composed",
            h3 { "Composed groups" }
            CommandPaletteList { label: "Grouped commands",
                CommandPaletteGroup { heading: "Recent Files",
                    CommandPaletteItem { value: "index", on_select, "index.tsx" }
                    CommandPaletteItem { value: "app", on_select, "App.tsx" }
                }
                CommandPaletteGroup { heading: "Commands",
                    CommandPaletteItem { value: "settings", on_select, "Open Settings" }
                    CommandPaletteItem { value: "terminal", on_select, "Toggle Terminal" }
                }
                CommandPaletteGroup { heading: "Preferences",
                    CommandPaletteItem { value: "theme", on_select, "Color Theme" }
                    CommandPaletteItem { value: "font", on_select, "Font Size" }
                }
            }
            output { id: "command-palette-group-composed-selection", "{selected()}" }
        }
    }
}

#[component]
pub(super) fn CommandPaletteGroupExamples() -> Element {
    rsx! {
        section { id: "command-palette-group-examples", "data-astryx-theme": "neutral",
            h2 { "CommandPaletteGroup" }
            p { "Select a command to see its value. Standalone examples use pointer activation; keyboard navigation is owned by the parent palette." }
            Basic {}
            ComposedShowcase {}
        }
    }
}
