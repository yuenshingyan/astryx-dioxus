use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ListFocusOrientation, UseListFocusOptions, use_list_focus};

#[path = "../examples/showcase/use_list_focus.rs"]
mod showcase;

use showcase::UseListFocusExamples;

#[test]
fn options_match_the_public_defaults() {
    let options = UseListFocusOptions::default();
    assert_eq!(options.item_selector, "[role=\"menuitem\"]");
    assert_eq!(options.orientation, ListFocusOrientation::Vertical);
    assert!(options.wrap && options.has_home_end);
    assert!(!options.has_paging && !options.has_roving_tab_index && !options.has_caret_guard);
    assert!(options.boundary_selector.is_none() && options.on_escape.is_none());
}

#[test]
fn focus_operations_are_safe_without_a_mounted_browser_root() {
    fn app() -> Element {
        let focus = use_list_focus(UseListFocusOptions {
            has_roving_tab_index: true,
            ..UseListFocusOptions::default()
        });
        focus.focus_item(-1);
        assert!(!focus.focus_first());
        assert!(!focus.focus_last());
        assert!(focus.get_items().is_empty());
        rsx! {
            div { role: "menu", aria_label: "Actions", onmounted: focus.list_ref,
                onkeydown: focus.handle_key_down, onfocusin: focus.handle_focus,
                button { role: "menuitem", "Rename" }
                button { role: "menuitem", tabindex: 3, "Export" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("tabindex=").count(), 1, "{html}");
    assert!(
        html.contains("tabindex=\"3\"") || html.contains("tabindex=3"),
        "{html}"
    );
    assert!(html.contains("aria-label=\"Actions\""), "{html}");
}

#[test]
fn examples_render_their_named_patterns_and_accessible_roles() {
    let mut dom = VirtualDom::new(UseListFocusExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "Vertical dropdown menu",
        "Horizontal toolbar with inline editors",
        "Horizontal tab strip",
        "Paged listbox",
        "Segmented single-tab-stop composite",
        "aria-haspopup=\"menu\"",
        "role=\"menuitem\"",
        "role=\"toolbar\"",
        "aria-label=\"Find text\"",
        "role=\"tablist\"",
        "role=\"tabpanel\"",
        "role=\"listbox\"",
        "role=\"option\"",
        "role=\"group\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
