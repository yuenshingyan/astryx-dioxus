use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CommandPaletteInput, InternationalizationProvider, MessagesByLocale};

#[path = "../examples/showcase/command_palette_input.rs"]
mod command_palette_input_examples;

use command_palette_input_examples::CommandPaletteInputExamples;

#[test]
fn explicit_empty_query_and_disabled_autofocus_are_preserved() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPaletteInput { value: "", has_auto_focus: false }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "value=\"\"",
        "placeholder=\"Search…\"",
        "aria-label=\"Search commands\"",
        "role=\"searchbox\"",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    for fragment in [
        "autofocus",
        "aria-controls",
        "aria-expanded",
        "aria-autocomplete",
        "aria-activedescendant",
        "astryx-command-palette-input__end",
    ] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
}

#[test]
fn named_recipes_render_custom_placeholder_and_display_only_mod_k_hint() {
    let mut dom = VirtualDom::new(|| rsx! { CommandPaletteInputExamples {} });
    dom.rebuild_in_place();
    let html = render(&dom);
    for id in [
        "command-palette-showcase-query",
        "command-palette-end-content-query",
    ] {
        let (_, input) = html
            .split_once(&format!("id=\"{id}\""))
            .expect("named example input");
        let (row, _) = input.split_once("</div>").expect("input row end");
        for fragment in [
            "placeholder=\"Search commands, files, or actions...\"",
            "aria-label=\"Search commands\"",
            "role=\"combobox\"",
            "astryx-command-palette-input__end",
            "role=\"img\"",
            "aria-label=\"Control + K\"",
            ">Ctrl</kbd>",
            ">K</kbd>",
        ] {
            assert!(row.contains(fragment), "{id}: missing {fragment}: {row}");
        }
        assert_eq!(row.matches("<kbd ").count(), 2, "{id}: {row}");
        for fragment in ["<button", "tabindex", "autofocus", "aria-keyshortcuts"] {
            assert!(
                !row.contains(fragment),
                "{id}: unexpected {fragment}: {row}"
            );
        }
    }
}

#[test]
fn blank_label_uses_translation_not_custom_placeholder() {
    let mut dom = VirtualDom::new(|| {
        let messages = MessagesByLocale::from([(
            "fr".into(),
            [(
                "@astryx.commandPalette.input.label".into(),
                "Rechercher des commandes".into(),
            )]
            .into(),
        )]);
        rsx! {
            InternationalizationProvider { locale: "fr", messages,
                CommandPaletteInput { label: "  ", placeholder: "Chercher ici" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("aria-label=\"Rechercher des commandes\""),
        "{html}"
    );
    assert!(html.contains("placeholder=\"Chercher ici\""), "{html}");
    assert!(!html.contains("aria-label=\"Chercher ici\""), "{html}");
    assert!(html.contains("data-autofocus=\"true\""), "{html}");
}
