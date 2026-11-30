use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseFocusTrapOptions, use_focus_trap};

#[path = "../examples/showcase/use_focus_trap.rs"]
mod showcase;

use showcase::UseFocusTrapExamples;

#[test]
fn active_trap_leaves_dialog_markup_and_tab_order_to_the_caller_in_ssr() {
    fn app() -> Element {
        let focus = use_focus_trap(UseFocusTrapOptions {
            is_active: true,
            on_escape: None,
        });
        assert!(!focus.focus_first());
        rsx! {
            div { role: "dialog", aria_label: "Edit", onmounted: focus.container_ref,
                button { tabindex: 0, "First" }
                button { "Last" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("role=\"dialog\""), "{html}");
    assert!(html.contains("aria-label=\"Edit\""), "{html}");
    assert_eq!(html.matches("tabindex=").count(), 1, "{html}");
    assert!(
        html.contains("<button tabindex=0>First</button>")
            || html.contains("<button tabindex=\"0\">First</button>"),
        "{html}"
    );
}

#[test]
fn quick_edit_panel_starts_closed_with_a_named_trigger() {
    let mut dom = VirtualDom::new(UseFocusTrapExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("useFocusTrap — Quick Edit Panel"), "{html}");
    assert!(html.contains("Update onboarding guide"), "{html}");
    assert!(html.contains("Quick edit"), "{html}");
    assert!(html.contains("aria-haspopup=\"dialog\""), "{html}");
    assert!(!html.contains("id=\"focus-trap-panel\""), "{html}");
}
