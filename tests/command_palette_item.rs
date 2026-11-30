use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::CommandPaletteItem;

#[test]
fn standalone_option_defaults_to_unhighlighted_unselected_and_enabled() {
    let html = render_element(rsx! {
        CommandPaletteItem { value: "new-file", "New File" }
    });
    for expected in [
        "role=\"option\"",
        "aria-selected=\"false\"",
        "data-value=\"new-file\"",
        "New File",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    for unexpected in [
        "aria-disabled=",
        "data-disabled=",
        "data-highlighted=",
        "data-selected=",
        "tabindex=",
    ] {
        assert!(
            !html.contains(unexpected),
            "unexpected {unexpected}: {html}"
        );
    }
}

#[test]
fn option_reflects_independent_states_and_owns_its_role() {
    let html = render_element(rsx! {
        CommandPaletteItem { id: "publish", value: "publish", is_selected: true, is_highlighted: true, is_disabled: true,
            role: "button", "aria-selected": "false", "Publish"
        }
    });
    for expected in [
        "id=\"publish\"",
        "role=\"option\"",
        "aria-selected=\"true\"",
        "aria-disabled=\"true\"",
        "data-value=\"publish\"",
        "data-highlighted=\"highlighted\"",
        "data-selected=\"selected\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("role=\"button\"") && !html.contains("tabindex="),
        "{html}"
    );
}
