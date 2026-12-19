use std::cell::Cell;
use std::rc::Rc;

use dioxus::events::onclick;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::Dialog;

#[test]
fn server_rendering_keeps_callbacks_inert_and_marks_only_modal_roots() {
    for is_inline in [false, true] {
        let calls = Rc::new(Cell::new(0));
        let seen = calls.clone();
        let mut dom = VirtualDom::new_with_props(
            move |(is_inline, calls): (bool, Rc<Cell<usize>>)| {
                rsx! {
                    Dialog { is_open: true, is_inline, label: "Callback owner", on_open_change: |_| {},
                        attributes: vec![onclick(move |_: MouseEvent| calls.set(calls.get() + 1))],
                        "data-caller-marker": "retained",
                        button { "Inner action" }
                    }
                }
            },
            (is_inline, seen),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(calls.get(), 0, "{html}");
        assert!(html.contains("data-caller-marker=\"retained\""), "{html}");
        assert!(html.contains("Inner action"), "{html}");
        assert!(!html.contains("onclick"), "{html}");
        assert_eq!(
            html.matches("data-astryx-layer-root").count(),
            usize::from(!is_inline),
            "{html}"
        );
        assert!(!html.contains(" open="), "{html}");
    }
}

#[test]
fn accepted_callbacks_do_not_relax_dialog_owned_attribute_guards() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { is_open: false, label: "Controlled owner", on_open_change: |_| {},
                attributes: vec![
                    onclick(|_: MouseEvent| {}),
                    Attribute::new("open", true, None, false),
                    Attribute::new("data-open", "true", None, false),
                    Attribute::new("data-astryx-dialog-owner", "caller-owner", None, false),
                    Attribute::new("data-astryx-layer-root", "caller-mark", None, false),
                    Attribute::new("aria-label", "Wrong label", None, false),
                ],
                "Body"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-open=\"false\""), "{html}");
    assert!(html.contains("aria-label=\"Controlled owner\""), "{html}");
    assert_eq!(html.matches("data-astryx-layer-root").count(), 1, "{html}");
    for rejected in ["caller-owner", "caller-mark", "Wrong label", " open="] {
        assert!(!html.contains(rejected), "{html}");
    }
}

#[test]
fn non_callback_click_attributes_remain_inert_in_both_modes() {
    for is_inline in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |is_inline: bool| {
                rsx! {
                    Dialog { is_inline, is_open: true, on_open_change: |_| {}, label: "Inert value",
                        attributes: vec![Attribute::new("onclick", "caller-script()", None, false)],
                        "Body"
                    }
                }
            },
            is_inline,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(!html.contains("caller-script"), "{html}");
        assert!(!html.contains("onclick"), "{html}");
    }
}
