use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{CommandPaletteGroup, CommandPaletteItem, CommandPaletteList};

#[test]
fn labelled_group_wraps_options_without_changing_their_selection_state() {
    let html = render_element(rsx! {
        CommandPaletteList { label: "Commands",
            CommandPaletteGroup { heading: "Navigation",
                CommandPaletteItem { value: "home", "Go Home" }
                CommandPaletteItem { value: "profile", is_selected: true, "View Profile" }
            }
        }
    });
    assert!(
        html.contains("role=\"listbox\" aria-label=\"Commands\"")
            && html.contains("role=\"group\" aria-label=\"Navigation\""),
        "{html}"
    );
    assert!(
        html.contains(
            "class=\"astryx-command-palette-group-heading\" aria-hidden=\"true\">Navigation</div>"
        ),
        "{html}"
    );
    assert!(
        html.contains("role=\"option\" aria-selected=\"false\" data-value=\"home\"")
            && html.contains("role=\"option\" aria-selected=\"true\" data-value=\"profile\""),
        "{html}"
    );
}

#[test]
fn root_keeps_caller_overrides() {
    let html = render_element(
        rsx! { CommandPaletteGroup { heading: "Actions", role: "region", "aria-label": "Shortcuts", id: "actions", class: "custom", style: "gap:0", span { "Save" } } },
    );
    for expected in [
        "role=\"region\"",
        "aria-label=\"Shortcuts\"",
        "id=\"actions\"",
        "astryx-command-palette-group custom",
        "style=\"gap:0\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("aria-label=").count(), 1, "{html}");
    assert!(!html.contains("role=\"group\""), "{html}");
}
