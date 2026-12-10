use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CommandPalette, CommandPaletteOption, SizeValue};

#[path = "../examples/showcase/command_palette.rs"]
mod command_palette_examples;

use command_palette_examples::CommandPaletteExamples;

#[test]
fn static_showcase_renders_five_pinned_commands_with_keyboard_guidance() {
    let mut dom = VirtualDom::new(|| rsx! { CommandPaletteExamples {} });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, recipe) = html
        .split_once("id=\"command-palette-examples\"")
        .expect("named static showcase");
    let (preview, _) = recipe
        .split_once("id=\"command-palette-trigger\"")
        .expect("additional modal launcher follows static preview");

    assert!(preview.contains("Command Palette"), "{preview}");
    assert!(preview.contains("role=\"combobox\""), "{preview}");
    assert!(
        preview.contains("aria-label=\"Search commands\""),
        "{preview}"
    );
    assert!(preview.contains("role=\"listbox\""), "{preview}");
    assert_eq!(preview.matches("role=\"option\"").count(), 5, "{preview}");
    let mut remaining = preview;
    for (value, label) in [
        ("home", "Home"),
        ("settings", "Settings"),
        ("profile", "Profile"),
        ("dashboard", "Dashboard"),
        ("help", "Help"),
    ] {
        let (_, row) = remaining
            .split_once(&format!("data-value=\"{value}\""))
            .unwrap_or_else(|| panic!("missing ordered command {value}: {preview}"));
        let (row, after) = row.split_once("</div>").expect("command row boundary");
        assert!(row.contains(label), "missing label {label}: {row}");
        remaining = after;
    }
    assert_eq!(preview.matches("data-highlighted=").count(), 1, "{preview}");
    assert_eq!(
        preview.matches("aria-selected=\"false\"").count(),
        5,
        "{preview}"
    );
    for hint in ["Navigate", "Select", "Close"] {
        assert!(remaining.contains(hint), "missing hint {hint}: {remaining}");
    }
    for fragment in ["<dialog ", "aria-modal=", "autofocus"] {
        assert!(
            !preview.contains(fragment),
            "unexpected {fragment}: {preview}"
        );
    }
}

#[test]
fn named_custom_footer_recipe_replaces_hints_with_supporting_tip_and_keycaps() {
    let mut dom = VirtualDom::new(|| rsx! { CommandPaletteExamples {} });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, recipe) = html
        .split_once("id=\"command-palette-custom-footer\"")
        .expect("named custom footer recipe");
    let (recipe, _) = recipe.split_once("</section>").expect("recipe boundary");
    assert!(
        recipe.contains("CommandPalette — Custom Footer"),
        "{recipe}"
    );
    assert_eq!(recipe.matches("role=\"option\"").count(), 2, "{recipe}");
    let (_, after_home) = recipe.split_once("Home").expect("Home command");
    let (_, after_settings) = after_home.split_once("Settings").expect("Settings command");
    let (_, footer) = after_settings
        .split_once("class=\"astryx-command-palette-footer\"")
        .expect("footer below commands");
    let (footer, _) = footer.split_once("</div>").expect("footer boundary");
    for fragment in [
        "Pro tip: use ",
        " to open anywhere",
        "data-type=\"supporting\"",
        "role=\"img\"",
        "aria-label=\"Control + K\"",
    ] {
        assert!(footer.contains(fragment), "missing {fragment}: {footer}");
    }
    assert_eq!(recipe.matches("Pro tip: use ").count(), 1, "{recipe}");
    assert_eq!(footer.matches("<kbd ").count(), 2, "{footer}");
    for fragment in ["Navigate", "Select", "Close", "<button", "tabindex="] {
        assert!(
            !footer.contains(fragment),
            "unexpected {fragment}: {footer}"
        );
    }
}

#[test]
fn custom_label_and_open_ended_dimensions_reach_the_dialog() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            div {
                CommandPalette {
                    is_open: true,
                    on_open_change: |_| {},
                    on_select: |_| {},
                    options: Vec::new(),
                    label: "Find project files",
                    width: SizeValue::from("min(92vw, 52rem)"),
                    max_height: SizeValue::from("calc(100dvh - 5rem)"),
                }
                CommandPalette {
                    is_open: true,
                    on_open_change: |_| {},
                    on_select: |_| {},
                    options: Vec::new(),
                    width: SizeValue::from(720),
                    max_height: SizeValue::from(360),
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    for fragment in [
        "aria-label=\"Find project files\"",
        "--_dialog-width:min(92vw, 52rem)",
        "--_dialog-max-height:calc(100dvh - 5rem)",
        "--_dialog-width:720px",
        "--_dialog-max-height:360px",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    assert_eq!(html.matches("<dialog ").count(), 2, "{html}");
}

#[test]
fn populated_inline_preview_has_highlight_without_modal_or_autofocus() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPalette {
                is_open: true,
                is_inline: true,
                on_open_change: |_| {},
                on_select: |_| {},
                options: vec![CommandPaletteOption {
                    value: "home".into(),
                    label: "Home".into(),
                }],
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("role=\"combobox\""), "{html}");
    assert!(html.contains("aria-activedescendant="), "{html}");
    assert!(html.contains("data-highlighted="), "{html}");
    for fragment in ["<dialog ", "aria-modal=", "autofocus"] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
}

#[test]
fn parent_preserves_rich_bootstrap_and_replaces_input_and_footer_slots() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPalette {
                is_open: true,
                is_inline: true,
                options: Vec::new(),
                on_open_change: |_| {},
                on_select: |_| {},
                input: rsx! { input { id: "custom-query", "aria-label": "Find actions" } },
                footer: rsx! { aside { "Caller guidance" } },
                empty_bootstrap_text: rsx! { strong { "Add your first command" } },
                empty_search_text: rsx! { em { "Try another query" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    for fragment in [
        "id=\"custom-query\"",
        "aria-label=\"Find actions\"",
        "<strong>Add your first command</strong>",
        "<aside>Caller guidance</aside>",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    for fragment in [
        "Search commands",
        "astryx-command-palette-input__control",
        "Type to search",
        "No results",
        "Try another query",
        "Navigate",
        "role=\"listbox\"",
    ] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
    assert_eq!(html.matches("<input ").count(), 1, "{html}");
    assert_eq!(html.matches("Caller guidance").count(), 1, "{html}");
    assert!(
        html.find("custom-query") < html.find("Add your first command")
            && html.find("Add your first command") < html.find("Caller guidance"),
        "{html}"
    );
}

#[test]
fn explicit_empty_bootstrap_element_suppresses_default_copy() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPalette {
                is_open: true,
                is_inline: true,
                options: Vec::new(),
                on_open_change: |_| {},
                on_select: |_| {},
                empty_bootstrap_text: rsx! { span { "aria-hidden": "true" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("astryx-command-palette-empty"), "{html}");
    assert!(
        html.contains("<span aria-hidden=\"true\"></span>"),
        "{html}"
    );
    assert!(!html.contains("Type to search"), "{html}");
    assert!(!html.contains("No results"), "{html}");
    assert!(html.contains("aria-label=\"Search commands\""), "{html}");
    assert!(html.contains("Navigate"), "{html}");
}
