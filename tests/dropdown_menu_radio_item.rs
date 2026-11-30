use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{DropdownMenuRadioGroup, DropdownMenuRadioItem};

#[test]
fn rows_reflect_controlled_value_and_disabled_state() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DropdownMenuRadioGroup { label: "Sort by", value: "newest", on_change: |_| {},
                DropdownMenuRadioItem { value: "newest", label: "Newest first" }
                DropdownMenuRadioItem { value: "oldest", label: "Oldest first", is_disabled: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let rows = html
        .split('<')
        .filter_map(|element| element.split_once('>').map(|(tag, _)| tag))
        .filter(|tag| tag.contains("role=\"menuitemradio\""))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2, "{html}");
    assert!(rows[0].contains("aria-checked=\"true\""), "{html}");
    assert!(!rows[0].contains("aria-disabled"), "{html}");
    assert!(rows[1].contains("aria-checked=\"false\""), "{html}");
    assert!(rows[1].contains("aria-disabled=\"true\""), "{html}");
    assert!(rows.iter().all(|row| row.contains("tabindex=\"-1\"")));
}

#[test]
fn rejects_radio_item_without_a_group() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ErrorBoundary { handle_error: |_| rsx! { p { "Missing radio group" } },
                DropdownMenuRadioItem { value: "newest", label: "Newest first" }
            }
        }
    });
    dom.rebuild_in_place();
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("Missing radio group"), "{html}");
    assert!(!html.contains("role=\"menuitemradio\""), "{html}");
}
