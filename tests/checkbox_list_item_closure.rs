use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CheckboxIndicatorState, CheckboxList, CheckboxListItem, List};

fn attribute<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    attrs
        .split_once(&format!(" {name}=\""))?
        .1
        .split('"')
        .next()
}

#[test]
fn standalone_states_and_idle_defaults_work_in_list_and_value_less_checkbox_list() {
    for is_group in [false, true] {
        for state in [
            CheckboxIndicatorState::Unchecked,
            CheckboxIndicatorState::Checked,
            CheckboxIndicatorState::Indeterminate,
        ] {
            let mut dom = VirtualDom::new_with_props(
                |(is_group, state)| {
                    let item = rsx! {
                        CheckboxListItem { label: "Delivery", is_checked: state }
                    };
                    if is_group {
                        rsx! { CheckboxList { label: "Preferences", {item} } }
                    } else {
                        rsx! { List { {item} } }
                    }
                },
                (is_group, state),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            assert_eq!(html.matches("<input ").count(), 1, "{html}");
            let input = html
                .split_once("<input ")
                .unwrap()
                .1
                .split('>')
                .next()
                .unwrap();
            let row = html
                .split_once("<li ")
                .unwrap()
                .1
                .split('>')
                .next()
                .unwrap();
            assert_eq!(attribute(row, "data-align"), Some("center"));
            assert_eq!(attribute(row, "aria-busy"), None);
            assert_eq!(attribute(input, "aria-busy"), None);
            assert_eq!(attribute(input, "aria-disabled"), None);
            assert!(!html.contains("astryx-spinner__rotor"), "{html}");
            assert_eq!(
                attribute(input, "data-checked"),
                Some(if state == CheckboxIndicatorState::Checked {
                    "true"
                } else {
                    "false"
                })
            );
            assert_eq!(
                attribute(input, "aria-checked"),
                (state == CheckboxIndicatorState::Indeterminate).then_some("mixed")
            );
        }
    }
}

#[test]
fn omitted_standalone_checked_state_defaults_to_unchecked() {
    let mut dom = VirtualDom::new(|| rsx! { List { CheckboxListItem { label: "Delivery" } } });
    dom.rebuild_in_place();
    let html = render(&dom);
    let input = html
        .split_once("<input ")
        .unwrap()
        .1
        .split('>')
        .next()
        .unwrap();
    assert_eq!(attribute(input, "data-checked"), Some("false"));
    assert_eq!(attribute(input, "aria-checked"), None);
}
