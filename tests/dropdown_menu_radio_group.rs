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
