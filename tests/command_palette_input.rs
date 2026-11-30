use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CommandPalette, CommandPaletteInput, CommandPaletteOption, InternationalizationProvider,
    MessagesByLocale,
};

#[test]
fn standalone_input_has_an_independent_name_and_no_popup_semantics() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPaletteInput { placeholder: "Filter actions", value: "open", end_content: rsx! { "Shortcut" } }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "role=\"searchbox\"",
        "aria-label=\"Search commands\"",
        "placeholder=\"Filter actions\"",
        "value=\"open\"",
        "autofocus",
        "Shortcut",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
    assert!(
        !html.contains("combobox")
            && !html.contains("aria-expanded")
            && !html.contains("aria-controls"),
        "{html}"
    );
}

#[test]
fn labels_use_the_catalog_without_overriding_caller_text() {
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
            InternationalizationProvider { locale: "fr-CA", messages,
                CommandPaletteInput {}
                CommandPaletteInput { label: "Find files", placeholder: "Type a filename" }
                CommandPalette { is_open: true, is_inline: true, options: Vec::new(), on_open_change: |_| {}, on_select: |_| {} }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(
        html.matches("aria-label=\"Rechercher des commandes\"")
            .count(),
        2,
        "{html}"
    );
    for fragment in [
        "placeholder=\"Search…\"",
        "aria-label=\"Find files\"",
        "placeholder=\"Type a filename\"",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    assert!(!html.contains("aria-label=\"Type a filename\""), "{html}");
}

#[test]
fn inline_palette_owns_popup_semantics_and_groups_spinner_before_custom_content() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPalette { is_open: true, is_inline: true, is_busy: true, on_open_change: |_| {}, on_select: |_| {}, options: vec![
                CommandPaletteOption { value: "home".into(), label: "Home".into() },
            ], input: rsx! {
                CommandPaletteInput { value: "caller value", has_auto_focus: true, listbox_id: "ignored-listbox",
                    end_content: rsx! { button { r#type: "button", "Clear search" } },
                }
            } }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "role=\"combobox\"",
        "aria-controls=\"astryx-command-palette-",
        "value=\"caller value\"",
        "aria-expanded=\"true\"",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    for fragment in ["autofocus", "ignored-listbox", "role=\"progressbar\""] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
    let (_, end) = html
        .split_once("class=\"astryx-command-palette-input__end\"")
        .expect("trailing slot");
    let (spinner, _) = end.split_once("Clear search").expect("clear button");
    assert!(
        spinner.contains("astryx-command-palette-input__spinner\" aria-hidden=\"true\""),
        "{spinner}"
    );
    assert!(spinner.contains("data-size=\"sm\""), "{spinner}");
}
