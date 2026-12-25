use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseFocusTrapOptions, use_focus_trap};

#[component]
fn TrapFixture(is_active: bool) -> Element {
    let trap = use_focus_trap(UseFocusTrapOptions {
        is_active,
        on_escape: Some(use_callback(|()| panic!("SSR must not dismiss the trap"))),
    });
    assert!(!trap.focus_first(), "SSR has no mounted focus targets");

    rsx! {
        button { id: "opener", "Open" }
        section { role: "dialog", aria_label: "Edit profile", onmounted: trap.container_ref,
            button { id: "first", "Save" }
            button { id: "last", "Cancel" }
        }
        button { id: "outside", "Continue" }
    }
}

#[test]
fn focus_trap_options_do_not_change_ssr_focus_order_or_dialog_semantics() {
    fn active() -> Element {
        rsx! { TrapFixture { is_active: true } }
    }

    fn inactive() -> Element {
        rsx! { TrapFixture { is_active: false } }
    }

    let mut active_dom = VirtualDom::new(active);
    active_dom.rebuild_in_place();
    let mut inactive_dom = VirtualDom::new(inactive);
    inactive_dom.rebuild_in_place();

    let html = render(&active_dom);
    assert_eq!(html, render(&inactive_dom));
    assert!(html.contains("role=\"dialog\""), "{html}");
    assert!(html.contains("aria-label=\"Edit profile\""), "{html}");
    assert!(!html.contains("tabindex"), "{html}");
    let mut remaining = html.as_str();
    for id in ["opener", "first", "last", "outside"] {
        let Some((_, rest)) = remaining.split_once(&format!("id=\"{id}\"")) else {
            panic!("missing or reordered focus target {id}: {html}");
        };
        remaining = rest;
    }
}
