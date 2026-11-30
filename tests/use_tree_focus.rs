use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseTreeFocusOptions, use_tree_focus};

#[path = "../examples/showcase/use_tree_focus.rs"]
mod showcase;

use showcase::UseTreeFocusExamples;

#[test]
fn defaults_leave_tab_stops_to_the_caller_and_enable_typeahead() {
    let options = UseTreeFocusOptions::default();
    assert_eq!(options.item_selector, "[role=\"treeitem\"]");
    assert!(!options.has_roving_tab_index);
    assert!(options.typeahead);
    assert!(options.is_item_disabled.is_none() && options.get_level.is_none());
    assert!(options.on_activate.is_none() && options.on_toggle_expand.is_none());
    assert!(options.on_active_change.is_none());
}

#[test]
fn bindings_are_inert_without_a_mounted_browser_tree() {
    fn app() -> Element {
        let focus = use_tree_focus(UseTreeFocusOptions {
            has_roving_tab_index: true,
            ..UseTreeFocusOptions::default()
        });
        assert!(!focus.focus_first());
        assert!(!focus.focus_last());
        rsx! {
            ul { role: "tree", onmounted: focus.tree_ref, onkeydown: focus.handle_key_down, onfocusin: focus.handle_focus,
                li { role: "treeitem", "First" }
                li { role: "treeitem", tabindex: 0, "Seed" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("tabindex=").count(), 1, "{html}");
    // Dioxus SSR emits integer attributes without quotes.
    assert!(html.contains(" tabindex=0>Seed</li>"), "{html}");
}

#[test]
fn custom_tree_example_starts_collapsed_with_a_named_tree_and_a_seed() {
    let mut dom = VirtualDom::new(UseTreeFocusExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "Hierarchical custom tree",
        "role=\"tree\"",
        "aria-label=\"Project documents\"",
        "aria-expanded=\"false\"",
        "aria-labelledby=\"use-tree-focus-projects\"",
        "Focus first item",
        "Focus last item",
        "Café notes",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("role=\"treeitem\"").count(), 2, "{html}");
    assert_eq!(html.matches(" tabindex=0>").count(), 1, "{html}");
    assert!(html.contains(" tabindex=0>Café notes</li>"), "{html}");
    assert!(!html.contains("Design brief"), "{html}");
}
