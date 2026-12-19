use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    CommandPalette, CommandPaletteItem, CommandPaletteOption, CommandPaletteWithOptions,
    TypeaheadOption, TypeaheadSearchSource,
};

#[test]
fn optional_standalone_states_keep_explicit_false_and_owned_semantics() {
    for highlight in [None, Some(false), Some(true)] {
        for selection in [None, Some(false), Some(true)] {
            let html = render_element(rsx! {
                CommandPaletteItem { id: "owned-row", value: "value", is_highlighted: highlight, is_selected: selection,
                    role: "button", "aria-selected": "wrong", "data-value": "wrong", "Label"
                }
            });
            assert_eq!(
                html.contains("data-highlighted="),
                highlight.unwrap_or(false),
                "{html}"
            );
            assert_eq!(
                html.contains("data-selected="),
                selection.unwrap_or(false),
                "{html}"
            );
            assert!(
                html.contains(&format!("aria-selected=\"{}\"", selection.unwrap_or(false))),
                "{html}"
            );
            assert!(html.contains("role=\"option\""), "{html}");
            assert!(html.contains("id=\"owned-row\""), "{html}");
            assert!(html.contains("data-astryx-pressable"), "{html}");
            assert!(!html.contains("wrong"), "{html}");
        }
    }
}

#[test]
fn generated_source_rows_derive_picker_state_and_preserve_disabled_identity() {
    let mut dom = VirtualDom::new(|| {
        let source = TypeaheadSearchSource::Local(
            [("alpha", false), ("disabled", true), ("beta", false)]
                .into_iter()
                .map(|(id, is_disabled)| TypeaheadOption {
                    id: id.to_owned(),
                    label: id.to_owned(),
                    is_disabled,
                    description: None,
                    group: None,
                    element: None,
                })
                .collect(),
        );
        rsx! { CommandPaletteWithOptions { is_open: true, is_inline: true, on_open_change: |_| {}, value: "beta", search_source: source } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let rows = html
        .split("class=\"astryx-command-palette-item ")
        .skip(1)
        .map(|row| row.split_once('>').expect("row tag").0)
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 3, "{html}");
    assert!(!rows[0].contains("data-selected="));
    assert!(rows[1].contains("data-disabled=\"disabled\""));
    assert!(!rows[1].contains("data-highlighted="));
    assert!(rows[2].contains("data-selected=\"selected\""));
    assert!(rows[2].contains("data-highlighted=\"highlighted\""));
    assert!(rows[2].contains("aria-selected=\"true\""));
}

#[test]
fn local_compatibility_palette_uses_context_without_persistent_selection() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPalette { is_open: true, is_inline: true, on_open_change: |_| {}, on_select: |_| {},
                options: vec![CommandPaletteOption { value: "first".to_owned(), label: "First".to_owned() }, CommandPaletteOption { value: "second".to_owned(), label: "Second".to_owned() }]
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(
        html.matches("data-highlighted=\"highlighted\"").count(),
        1,
        "{html}"
    );
    assert!(!html.contains("data-selected="), "{html}");
    assert_eq!(html.matches("aria-selected=\"false\"").count(), 2, "{html}");
}
