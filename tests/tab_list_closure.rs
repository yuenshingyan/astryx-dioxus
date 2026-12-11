use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ElementSize, Tab, TabList};

#[test]
fn all_sizes_inherit_and_selection_is_owned_by_the_list() {
    for (size, token) in [
        (ElementSize::Small, "sm"),
        (ElementSize::Medium, "md"),
        (ElementSize::Large, "lg"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |size: ElementSize| {
                rsx! {
                    TabList { value: "second", size, on_change: |_| {},
                        Tab { value: "first", label: "First", is_selected: true }
                        Tab { value: "second", label: "Second" }
                    }
                }
            },
            size,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let sized_elements: Vec<_> = html
            .split('<')
            .filter_map(|element| element.split('>').next())
            .filter(|tag| tag.starts_with("nav ") || tag.contains("data-tab-value="))
            .collect();
        assert_eq!(sized_elements.len(), 3, "{html}");
        for tag in sized_elements {
            assert!(tag.contains(&format!("data-size=\"{token}\"")), "{tag}");
        }
        assert_eq!(html.matches("aria-current=\"true\"").count(), 1, "{html}");
        let first = html
            .split("data-tab-value=\"first\"")
            .nth(1)
            .unwrap()
            .split('>')
            .next()
            .unwrap();
        let second = html
            .split("data-tab-value=\"second\"")
            .nth(1)
            .unwrap()
            .split('>')
            .next()
            .unwrap();
        assert!(!first.contains("aria-current"), "{html}");
        assert!(second.contains("aria-current=\"true\""), "{html}");
    }
}

#[test]
fn explicit_auto_and_scroll_have_the_same_server_contract() {
    for overflow in ["auto", "scroll"] {
        let mut dom = VirtualDom::new_with_props(
            |overflow: &'static str| {
                rsx! {
                    TabList { value: "first", overflow, layout: "hug", on_change: |_| {},
                        Tab { value: "first", label: "First" }
                    }
                }
            },
            overflow,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains("data-scroll=\"true\""), "{html}");
        assert_eq!(html.matches("data-scroll-edge=").count(), 2, "{html}");
        assert!(!html.contains("data-layout="), "{html}");
        assert!(!html.contains("data-divider="), "{html}");
        assert!(!html.contains("data-full-bleed="), "{html}");
    }
}
