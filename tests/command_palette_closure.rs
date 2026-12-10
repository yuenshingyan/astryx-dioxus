use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CommandPalette, CommandPaletteOption, SizeValue};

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
