use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{CommandPalette, CommandPaletteFooter, CommandPaletteOption};

#[test]
fn default_hints_use_kbd_and_accept_localized_text() {
    let html = render_element(rsx! { CommandPaletteFooter { navigate_label: "Naviguer" } });
    assert_eq!(html.matches("<kbd ").count(), 4, "{html}");
    for text in ["Naviguer", "Select", "Close"] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
    let mut remaining = html.as_str();
    for name in ["Up arrow", "Down arrow", "Enter", "Escape"] {
        let label = format!("aria-label=\"{name}\"");
        remaining = remaining
            .split_once(label.as_str())
            .unwrap_or_else(|| panic!("missing or out-of-order key {name}: {html}"))
            .1;
    }
    let root = html.split_once('>').unwrap().0;
    assert!(
        !root.contains("role=") && !root.contains("aria-label=") && !root.contains("tabindex="),
        "{root}"
    );
}

#[test]
fn custom_content_replaces_defaults_and_root_attributes_are_forwarded() {
    let html = render_element(
        rsx! { CommandPaletteFooter { id: "guidance", class: "custom", style: "gap:0", a { href: "/help", "Help" } } },
    );
    for expected in [
        "astryx-command-palette-footer custom",
        "id=\"guidance\"",
        "style=\"gap:0\"",
        "<a href=\"/help\">Help</a>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("<kbd") && !html.contains("Navigate"),
        "{html}"
    );
}

#[test]
fn palette_without_footer_shows_one_set_of_default_hints_below_results() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPalette {
                is_open: true,
                is_inline: true,
                on_open_change: |_| {},
                on_select: |_| {},
                options: vec![CommandPaletteOption { value: "new-file".into(), label: "New File".into() }],
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(
        html.matches("class=\"astryx-command-palette-footer\"")
            .count(),
        1,
        "{html}"
    );
    let (_, after_results) = html.split_once("New File").expect("palette results");
    let (_, guidance) = after_results
        .split_once("class=\"astryx-command-palette-footer\"")
        .expect("footer below results");
    assert_eq!(guidance.matches("<kbd ").count(), 4, "{html}");
    for label in ["Navigate", "Select", "Close"] {
        assert!(guidance.contains(label), "missing {label}: {html}");
    }
}

#[test]
fn palette_footer_slot_replaces_guidance_and_preserves_layout_styles() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CommandPalette {
                is_open: true,
                is_inline: true,
                on_open_change: |_| {},
                on_select: |_| {},
                options: Vec::new(),
                footer: rsx! {
                    CommandPaletteFooter { class: "custom-guidance", style: "justify-content:end",
                        "Tip: Type a command name"
                    }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, after_empty) = html.split_once("Type to search").expect("empty bootstrap");
    let (_, layout_footer) = after_empty
        .split_once("class=\"astryx-layout-footer ")
        .expect("footer band below empty bootstrap");
    for fragment in [
        "data-divider=\"true\"",
        "--_layout-footer-padding:var(--spacing-0);",
        "class=\"astryx-command-palette-footer custom-guidance\"",
        "style=\"justify-content:end\"",
        "Tip: Type a command name",
    ] {
        assert!(
            layout_footer.contains(fragment),
            "missing {fragment}: {html}"
        );
    }
    assert_eq!(
        html.matches("Tip: Type a command name").count(),
        1,
        "{html}"
    );
    for fragment in ["<kbd", "Navigate", "Select", "Close"] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
}
