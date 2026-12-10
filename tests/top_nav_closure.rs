use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{TopNav, TopNavItem, TopNavMenu, TopNavMenuItemData};

#[test]
fn center_without_end_keeps_a_balancing_region() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNav { heading: rsx! { "Brand" }, center_content: rsx! { "Destinations" } }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.starts_with("<nav "), "{html}");
    assert!(html.contains("aria-label=\"Top navigation\""), "{html}");
    assert!(html.contains("astryx-top-nav__center"), "{html}");
    assert!(html.contains("data-balanced=\"true\""), "{html}");
    let heading = html.find("Brand").expect("heading content");
    let center = html.find("Destinations").expect("center content");
    assert!(heading < center, "{html}");
}

#[test]
fn ordinary_slots_accept_breadcrumbs_search_cta_and_shallow_more_menu() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNav {
                heading: rsx! { a { href: "#brand", "Brand" } },
                start_content: rsx! {
                    nav { "aria-label": "Breadcrumbs", a { href: "#workspace", "Workspace" } }
                    TopNavItem { label: "Home", href: "#home" }
                    TopNavMenu { label: "More", items: vec![TopNavMenuItemData {
                        title: "Reports".into(),
                        description: None,
                        icon: None,
                        href: Some("#reports".into()),
                        onclick: None,
                        should_keep_open: false,
                    }] }
                },
                end_content: rsx! {
                    input { r#type: "search", "aria-label": "Search destinations" }
                    a { href: "#upgrade", "Upgrade" }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Top navigation\""), "{html}");
    assert!(html.contains("aria-label=\"Breadcrumbs\""), "{html}");
    assert!(html.contains("href=\"#home\""), "{html}");
    assert!(html.contains("aria-haspopup=\"menu\""), "{html}");
    assert!(html.contains("More") && html.contains("Reports"), "{html}");
    assert!(html.contains("type=\"search\""), "{html}");
    assert!(
        html.contains("aria-label=\"Search destinations\""),
        "{html}"
    );
    assert!(html.contains("href=\"#upgrade\""), "{html}");
    assert!(!html.contains("astryx-top-nav__center"), "{html}");
    assert!(!html.contains("data-balanced"), "{html}");
}
