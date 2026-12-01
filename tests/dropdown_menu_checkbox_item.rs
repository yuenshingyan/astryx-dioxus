use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::DropdownMenuCheckboxItem;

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
