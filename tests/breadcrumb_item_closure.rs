use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{BreadcrumbItem, Breadcrumbs, DropdownMenuItemData, DropdownMenuOption};

#[component]
fn MenuPrecedenceFixture(is_current: bool) -> Element {
    let mut sibling = DropdownMenuItemData::new("Sibling");
    sibling.href = Some("/sibling".into());
    rsx! {
        Breadcrumbs {
            BreadcrumbItem {
                is_current,
                href: "/ignored-destination",
                on_click: |_| {},
                render_link: |_| rsx! { a { "Unexpected router" } },
                menu: vec![DropdownMenuOption::Item(sibling)],
                start_icon: rsx! { svg { "data-testid": "start-art", "aria-hidden": "true" } },
                strong { "Choose location" }
            }
        }
    }
}

#[test]
fn data_menu_precedes_destination_and_renderer_for_current_and_noncurrent_items() {
    for is_current in [false, true] {
        let html = render_element(rsx! { MenuPrecedenceFixture { is_current } });
        assert!(!html.contains("/ignored-destination"), "{html}");
        assert!(!html.contains("Unexpected router"), "{html}");
        assert_eq!(html.matches("<button ").count(), 1, "{html}");
        let button = html.split_once("<button ").unwrap().1;
        let (attributes, content) = button.split_once('>').unwrap();
        assert!(attributes.contains("type=\"button\""), "{html}");
        assert!(attributes.contains("aria-haspopup=\"menu\""), "{html}");
        assert!(attributes.contains("aria-expanded=\"false\""), "{html}");
        assert_eq!(
            attributes.contains("aria-current=\"page\""),
            is_current,
            "{html}"
        );
        let content = content.split_once("</button>").unwrap().0;
        let icon = content.find("data-testid=\"start-art\"").unwrap();
        let label = content.find("<strong>Choose location</strong>").unwrap();
        let chevron = content.find("astryx-breadcrumb-item__chevron").unwrap();
        assert!(icon < label && label < chevron, "{html}");
        assert_eq!(content.matches("aria-hidden=\"true\"").count(), 2, "{html}");
        assert!(html.contains("href=\"/sibling\""), "{html}");
    }
}

#[test]
fn explicit_current_opt_out_and_omission_preserve_distinct_public_states() {
    let html = render_element(rsx! {
        Breadcrumbs {
            BreadcrumbItem { is_current: true, href: "/ignored", strong { "Current" } }
            BreadcrumbItem { is_current: false, href: "/excluded", "Excluded" }
            BreadcrumbItem { href: "/automatic", "Automatic" }
        }
    });
    let items: Vec<_> = html.split("<li ").skip(1).collect();
    assert_eq!(items.len(), 3, "{html}");
    for (item, state) in items.iter().zip(["current", "excluded", "auto"]) {
        let attributes = item.split_once('>').unwrap().0;
        assert!(
            attributes.contains(&format!("data-current=\"{state}\"")),
            "{html}"
        );
        assert!(!attributes.contains("aria-current="), "{html}");
    }
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{html}");
    assert!(
        html.contains("aria-current=\"page\"><strong>Current</strong></span>"),
        "{html}"
    );
    assert!(!html.contains("href=\"/ignored\""), "{html}");
    assert!(html.contains("href=\"/excluded\""), "{html}");
    assert!(html.contains("href=\"/automatic\""), "{html}");
}
