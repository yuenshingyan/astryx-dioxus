use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::Mutation;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{DropdownMenuCheckboxItem, DropdownMenuGroup};

#[test]
fn checked_and_disabled_are_independent_and_rows_are_not_tab_stops() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DropdownMenuCheckboxItem { label: "Grid", value: true }
            DropdownMenuCheckboxItem { label: "Guides", value: false, is_disabled: true }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("role=\"menuitemcheckbox\"").count(), 2);
    assert_eq!(html.matches("tabindex=\"-1\"").count(), 2);
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 2);
    assert!(!html.contains("<input"));
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 1);
    for attribute in [
        "aria-checked=\"true\"",
        "aria-checked=\"false\"",
        "aria-disabled=\"true\"",
    ] {
        assert!(html.contains(attribute), "missing {attribute}: {html}");
    }
}

#[test]
fn activation_requests_inverse_without_committing_and_disabled_rows_emit_nothing() {
    for value in [false, true] {
        for is_disabled in [false, true] {
            let requests = Rc::new(RefCell::new(Vec::new()));
            let mut dom = VirtualDom::new_with_props(
                |(value, is_disabled, requests): (bool, bool, Rc<RefCell<Vec<bool>>>)| {
                    rsx! {
                        DropdownMenuCheckboxItem { label: "Grid", value, is_disabled,
                            on_change: move |checked| requests.borrow_mut().push(checked),
                        }
                    }
                },
                (value, is_disabled, requests.clone()),
            );
            let mutations = dom.rebuild_to_vec();
            let row = mutations
                .edits
                .iter()
                .find_map(|mutation| match mutation {
                    Mutation::NewEventListener { name, id } if name == "click" => Some(*id),
                    _ => None,
                })
                .expect("the checkbox row should listen for click");

            // Without a caller commit, repeated requests must use the same controlled value.
            for _ in 0..2 {
                let click = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), true);
                dom.runtime().handle_event("click", click.into_any(), row);
                dom.render_immediate_to_vec();
                let html = render(&dom);
                assert!(
                    html.contains(&format!("aria-checked=\"{value}\"")),
                    "{html}"
                );
            }
            let expected = if is_disabled { vec![] } else { vec![!value; 2] };
            assert_eq!(*requests.borrow(), expected);
        }
    }
}

#[test]
fn titled_group_rows_own_checkbox_semantics_even_with_conflicting_attributes() {
    for value in [false, true] {
        for is_disabled in [false, true] {
            let mut dom = VirtualDom::new_with_props(
                |(value, is_disabled)| {
                    rsx! {
                        DropdownMenuGroup { title: rsx! { "On completion" },
                            DropdownMenuCheckboxItem { label: "Notify me", value, is_disabled,
                                attributes: vec![
                                    Attribute::new("role", "checkbox", None, false),
                                    Attribute::new("aria-checked", "mixed", None, false),
                                    Attribute::new("tabindex", "0", None, false),
                                ],
                            }
                        }
                    }
                },
                (value, is_disabled),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            assert_eq!(html.matches("role=\"group\"").count(), 1, "{html}");
            assert!(html.contains("On completion"), "{html}");
            assert!(html.contains("aria-labelledby=\"astryx-dropdown-menu-heading-"));
            assert_eq!(html.matches("role=\"menuitemcheckbox\"").count(), 1);
            assert_eq!(html.matches("aria-checked=").count(), 1);
            assert!(html.contains(&format!("aria-checked=\"{value}\"")));
            assert_eq!(html.matches("tabindex=\"-1\"").count(), 1);
            assert!(!html.contains("role=\"checkbox\""));
            assert!(!html.contains("aria-checked=\"mixed\""));
            assert!(!html.contains("<input"));
            let marker = html
                .split('<')
                .find(|tag| tag.contains("astryx-checkbox-indicator"))
                .expect("shared checkbox indicator should be rendered");
            assert!(marker.contains("aria-hidden=\"true\""), "{marker}");
            assert!(!marker.contains("role="), "{marker}");
            assert!(!marker.contains("aria-checked="), "{marker}");
            assert!(!marker.contains("tabindex="), "{marker}");
        }
    }
}

#[test]
fn closing_policy_is_owned_by_the_checkbox_row() {
    for has_close_on_select in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |has_close_on_select| {
                rsx! {
                    DropdownMenuCheckboxItem { label: "Grid", value: true, has_close_on_select,
                        attributes: vec![Attribute::new("data-astryx-menu-keep-open", "caller", None, false)],
                    }
                }
            },
            has_close_on_select,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(!html.contains("caller"));
        assert_eq!(
            html.contains("data-astryx-menu-keep-open=\"true\""),
            !has_close_on_select,
        );
    }
}
