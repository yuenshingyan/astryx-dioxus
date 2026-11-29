use dioxus::prelude::*;

use astryx_dioxus::{
    CommandPaletteGroup, CommandPaletteItem, CommandPaletteList, ToastOptions, ToastViewport,
    use_toast,
};

#[component]
fn CommandLists() -> Element {
    let show_toast = use_toast();
    let on_select = move |value: String| {
        let message = match value.as_str() {
            "home" => "Demo: Home would open here",
            "settings" => "Demo: settings would open here",
            "profile" => "Demo: your profile would open here",
            "new-file" => "Demo: a new file would be created here",
            "search" => "Demo: file search would open here",
            "save" => "Demo: all files would be saved here",
            _ => return,
        };
        if let Some(show_toast) = &show_toast {
            show_toast(ToastOptions::new(rsx! { "{message}" }));
        }
    };
    let on_select = EventHandler::new(on_select);
    rsx! {
        p { "Standalone result lists. Click an available command to preview its action." }
        h3 { "CommandPaletteList — Item States" }
        CommandPaletteList { id: "command-list-basic", style: "max-width:360px",
            CommandPaletteItem { value: "home", on_select, "Go Home" }
            CommandPaletteItem { value: "settings", on_select, is_highlighted: true, "Open Settings" }
            CommandPaletteItem { value: "profile", on_select, is_selected: true, "View Profile" }
            CommandPaletteItem { value: "help", is_disabled: true, "Help (unavailable)" }
        }
        h3 { "CommandPaletteList" }
        CommandPaletteList { id: "command-list-grouped", label: "Grouped commands", style: "max-width:360px;max-height:160px",
            CommandPaletteGroup { heading: "Navigation",
                CommandPaletteItem { value: "home", on_select, "Go Home" }
                CommandPaletteItem { value: "settings", on_select, "Open Settings" }
                CommandPaletteItem { value: "profile", on_select, "View Profile" }
            }
            CommandPaletteGroup { heading: "Actions",
                CommandPaletteItem { value: "new-file", on_select, "New File" }
                CommandPaletteItem { value: "search", on_select, is_highlighted: true, "Search Files" }
                CommandPaletteItem { value: "save", on_select, "Save All" }
            }
        }
    }
}

#[component]
pub(super) fn CommandPaletteListExamples() -> Element {
    rsx! {
        section { id: "command-palette-list-examples", "data-astryx-theme": "neutral",
            h2 { "Command Palette List" }
            ToastViewport { CommandLists {} }
        }
    }
}
