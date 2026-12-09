use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CommandPaletteInput, InternationalizationProvider, MessagesByLocale};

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
