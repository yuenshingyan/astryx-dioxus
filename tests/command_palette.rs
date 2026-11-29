use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{CommandPalette, CommandPaletteOption};

#[test]
fn modal_defaults_to_a_named_dialog_with_a_focusable_query() {
    let html = render_element(rsx! {
        CommandPalette { is_open: true, on_open_change: |_| {}, on_select: |_| {}, options: vec![
            CommandPaletteOption { value: "home".into(), label: "Home".into() },
        ] }
    });

    for fragment in [
        "<dialog ",
        "aria-label=\"Command palette\"",
        "--_dialog-width:640px",
        "--_dialog-max-height:480px",
        "data-autofocus=\"true\"",
        "aria-label=\"Search commands\"",
        "role=\"combobox\"",
        "aria-expanded=\"true\"",
        "aria-activedescendant=",
        "role=\"listbox\"",
        "aria-label=\"Commands\"",
        "aria-selected=\"false\"",
        "data-highlighted=",
        "Navigate",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
}

#[test]
fn empty_inline_bootstrap_has_no_modal_focus_or_listbox() {
    let html = render_element(rsx! {
        CommandPalette { is_open: true, is_inline: true, on_open_change: |_| {}, on_select: |_| {},
            options: Vec::new(), footer: rsx! { em { "Custom tip" } },
        }
    });

    for fragment in [
        "role=\"combobox\"",
        "aria-expanded=\"false\"",
        "class=\"astryx-command-palette-list\"",
        "role=\"status\"",
        "Type to search",
        "<em>Custom tip</em>",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    for fragment in [
        "<dialog ",
        "autofocus",
        "aria-controls=",
        "aria-activedescendant=",
        "role=\"listbox\"",
        "aria-label=\"Commands\"",
        "Navigate",
    ] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
}
