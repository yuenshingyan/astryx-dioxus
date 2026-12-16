use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseGridFocusOptions, use_grid_focus};

#[path = "../examples/showcase/use_grid_focus.rs"]
mod showcase;

use showcase::UseGridFocusExamples;

#[test]
fn options_require_columns_and_default_to_focus_only() {
    let options = UseGridFocusOptions::new(4);
    assert_eq!(options.columns, 4);
    assert_eq!(
        options.cell_selector,
        r#"button:not([disabled]), [tabindex]:not([tabindex="-1"])"#
    );
    assert!(!options.has_roving_tab_index);
    assert!(options.is_cell_focusable.is_none() && options.get_focus_target.is_none());
    assert!(options.on_navigate_before.is_none() && options.on_navigate_after.is_none());
    assert!(options.on_page_up.is_none() && options.on_page_down.is_none());
}

#[test]
fn focus_is_inert_without_a_mounted_browser_grid() {
    fn app() -> Element {
        let focus = use_grid_focus(UseGridFocusOptions {
            has_roving_tab_index: true,
            ..UseGridFocusOptions::new(2)
        });
        assert!(!focus.focus_cell(-7));
        assert!(!focus.focus_first());
        assert!(!focus.focus_last());
        rsx! {
            div { onmounted: focus.grid_ref, onkeydown: focus.handle_key_down,
                onfocusin: focus.handle_focus,
                button { tabindex: 3, "First" }
                button { "Second" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("tabindex=").count(), 1, "{html}");
    // Dioxus SSR emits integer attributes without quotes.
    assert!(html.contains("tabindex=3>First</button>"), "{html}");
}

#[test]
fn examples_render_named_patterns_with_a_calendar_seed_and_accessible_labels() {
    let mut dom = VirtualDom::new(UseGridFocusExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "Focus-only grid",
        "Roving-tabindex calendar grid",
        "useGridFocus — Color Swatch Grid",
        "aria-label=\"Colors\"",
        "Selected: Red",
        "aria-label=\"Black\" aria-pressed=\"false\"",
        "aria-label=\"Number grid\"",
        "aria-label=\"Calendar month\"",
        "role=\"gridcell\"",
        "aria-label=\"2026-04-01\" tabindex=0>",
        "2026-04</caption>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("aria-pressed=").count(), 16, "{html}");
    assert_eq!(html.matches("aria-pressed=\"true\"").count(), 1, "{html}");
    assert_eq!(html.matches("tabindex=0>").count(), 1, "{html}");
    assert_eq!(html.matches("tabindex=-1>").count(), 29, "{html}");
    assert_eq!(html.matches("tabindex=").count(), 30, "{html}");
}
