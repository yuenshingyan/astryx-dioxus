use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::CommandPaletteEmpty;

#[path = "../examples/showcase/command_palette_empty.rs"]
mod showcase;

use showcase::CommandPaletteEmptyExamples;

#[test]
fn named_examples_render_distinct_bootstrap_content_in_inline_palettes() {
    let mut dom = VirtualDom::new(|| rsx! { CommandPaletteEmptyExamples {} });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    for fragment in [
        "<h3>CommandPaletteEmpty — Basic</h3>",
        "<h3>CommandPaletteEmpty</h3>",
        "No commands available. Add a command to get started.</",
        "No commands available yet</",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    for fragment in ["role=\"combobox\"", "class=\"astryx-command-palette-list\""] {
        assert_eq!(html.matches(fragment).count(), 2, "{fragment}: {html}");
    }
    for fragment in [
        "<dialog ",
        "role=\"listbox\"",
        "aria-controls=",
        "role=\"status\"",
        "aria-live=",
        "Type to search",
        "No commands match your search.",
    ] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
}

#[test]
fn empty_surface_preserves_caller_content_without_adding_semantics() {
    let html = render_element(rsx! {
        CommandPaletteEmpty { id: "empty", class: "custom", style: "padding:0", "data-testid": "empty-results",
            a { href: "/help", "Search help" }
        }
    });
    assert!(html.starts_with("<div "), "{html}");
    for expected in [
        "id=\"empty\"",
        "astryx-command-palette-empty custom",
        "style=\"padding:0\"",
        "data-testid=\"empty-results\"",
        "<a href=\"/help\">Search help</a>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    for unexpected in ["role=", "aria-live=", "tabindex="] {
        assert!(
            !html.contains(unexpected),
            "unexpected {unexpected}: {html}"
        );
    }
}
