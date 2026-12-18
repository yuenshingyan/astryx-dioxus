use dioxus::prelude::*;

use astryx_dioxus::{
    CommandPaletteGroup, CommandPaletteItem, CommandPaletteList, CommandPaletteWithOptions,
    ToastOptions, ToastViewport, TypeaheadOption, create_static_source, use_toast,
};

#[component]
fn Basic() -> Element {
    let mut selected = use_signal(String::new);
    let show_toast = use_toast();
    let on_select = EventHandler::new(move |value: String| {
        let message = match value.as_str() {
            "home" => Some("Demo: Home would open here"),
            "dashboard" => Some("Demo: the dashboard would open here"),
            "new-file" => Some("Demo: a new file would be created here"),
            "save-all" => Some("Demo: all files would be saved here"),
            _ => None,
        };
        selected.set(value);
        if let (Some(show), Some(message)) = (&show_toast, message) {
            let _ = show(ToastOptions::new(rsx! { "{message}" }));
        }
    });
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
fn DataDrivenShowcase() -> Element {
    let source = use_hook(|| {
        let items = [
            ("index", "index.tsx", "Recent Files"),
            ("app", "App.tsx", "Recent Files"),
            ("settings", "Open Settings", "Commands"),
            ("terminal", "Toggle Terminal", "Commands"),
            ("theme", "Color Theme", "Preferences"),
            ("font", "Font Size", "Preferences"),
        ]
        .into_iter()
        .map(|(id, label, group)| TypeaheadOption {
            id: id.into(),
            label: label.into(),
            group: Some(group.into()),
            description: None,
            element: None,
            is_disabled: false,
        })
        .collect();
        create_static_source(items).try_into_search_source()
    });
    match source {
        Ok(source) => rsx! {
            section { id: "command-palette-group-data",
                h3 { "CommandPaletteGroup — data-driven" }
                CommandPaletteWithOptions { is_open: true, is_inline: true, on_open_change: |_| {}, search_source: source }
            }
        },
        Err(err) => rsx! { p { role: "alert", "{err}" } },
    }
}

#[component]
pub(super) fn CommandPaletteGroupExamples() -> Element {
    rsx! {
        section { id: "command-palette-group-examples", "data-astryx-theme": "neutral",
            h2 { "CommandPaletteGroup" }
            p { "Basic actions show the source notification; the outputs also report diagnostic values. Standalone items use pointer activation; keyboard navigation is owned by the data-driven parent palette." }
            ToastViewport { label: "Command palette example notifications",
                Basic {}
                ComposedShowcase {}
                DataDrivenShowcase {}
            }
        }
    }
}
