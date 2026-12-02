use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::Mutation;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{DropdownMenuRadioGroup, DropdownMenuRadioItem};

#[test]
fn no_selection_leaves_every_row_unchecked_and_preserves_both_names() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            h3 { id: "sort-heading", "Sort options" }
            DropdownMenuRadioGroup {
                label: "Sort by", "aria-labelledby": "sort-heading", value: None::<String>, on_change: |_| {},
                DropdownMenuRadioItem { value: "newest", label: "Newest" }
                DropdownMenuRadioItem { value: "oldest", label: "Oldest" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("role=\"group\""), "{html}");
    assert!(html.contains("aria-label=\"Sort by\""), "{html}");
    assert!(html.contains("aria-labelledby=\"sort-heading\""), "{html}");
    assert_eq!(html.matches("role=\"menuitemradio\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-checked=\"false\"").count(), 2, "{html}");
    assert!(!html.contains("data-astryx-menu-keep-open"), "{html}");
}

#[test]
fn selecting_requests_the_item_value_without_changing_uncommitted_selection() {
    let requests = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        |requests: Rc<RefCell<Vec<String>>>| {
            rsx! {
                DropdownMenuRadioGroup {
                    label: "Sort by", value: None::<String>, has_close_on_select: false,
                    on_change: move |value| requests.borrow_mut().push(value),
                    DropdownMenuRadioItem { value: "oldest", label: "Oldest first" }
                }
            }
        },
        requests.clone(),
    );
    let mutations = dom.rebuild_to_vec();
    let row = mutations
        .edits
        .iter()
        .find_map(|mutation| match mutation {
            Mutation::NewEventListener { name, id } if name == "click" => Some(*id),
            _ => None,
        })
        .expect("the radio row should listen for click");
    assert!(render(&dom).contains("aria-checked=\"false\""));

    let click = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), true);
    dom.runtime().handle_event("click", click.into_any(), row);
    dom.render_immediate_to_vec();

    assert_eq!(requests.borrow().as_slice(), ["oldest"]);
    let html = render(&dom);
    assert!(html.contains("aria-checked=\"false\""), "{html}");
    assert!(!html.contains("aria-checked=\"true\""), "{html}");
}

#[test]
fn keep_open_policy_reaches_each_row() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DropdownMenuRadioGroup { label: "Sort by", value: "newest", on_change: |_| {}, has_close_on_select: false,
                DropdownMenuRadioItem { value: "newest", label: "Newest" }
                DropdownMenuRadioItem { value: "oldest", label: "Oldest" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(
        html.matches("data-astryx-menu-keep-open=\"true\"").count(),
        2,
        "{html}"
    );
    assert_eq!(html.matches("aria-checked=\"true\"").count(), 1, "{html}");
}
