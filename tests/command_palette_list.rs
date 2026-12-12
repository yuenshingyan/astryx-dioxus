use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{CommandPaletteEmpty, CommandPaletteItem, CommandPaletteList};

#[test]
fn standalone_list_owns_its_role_and_label() {
    let html = render_element(rsx! {
        CommandPaletteList { label: "Files", id: "results", class: "custom", role: "group", "aria-label": "Not the name",
            CommandPaletteItem { value: "readme", "README" }
        }
    });
    for expected in [
        "role=\"listbox\"",
        "aria-label=\"Files\"",
        "id=\"results\"",
        "astryx-command-palette-list custom",
        "role=\"option\"",
        "data-value=\"readme\"",
        "README",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("Not the name") && !html.contains("role=\"group\""),
        "{html}"
    );
}

#[test]
fn standalone_list_keeps_its_default_name_with_empty_state_content() {
    let html = render_element(rsx! {
        CommandPaletteList {
            CommandPaletteEmpty { "No commands to show" }
        }
    });
    for expected in [
        "role=\"listbox\"",
        "aria-label=\"Commands\"",
        "No commands to show",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
