use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{BreadcrumbItem, Breadcrumbs, BreadcrumbsVariant};

#[test]
fn default_and_supporting_variants_reach_every_item() {
    assert_eq!(BreadcrumbsVariant::default(), BreadcrumbsVariant::DEFAULT);
    let default = render_element(rsx! {
        Breadcrumbs {
            BreadcrumbItem { href: "/", "Home" }
            BreadcrumbItem { is_current: true, "Details" }
        }
    });
    let supporting = render_element(rsx! {
        Breadcrumbs { variant: BreadcrumbsVariant::SUPPORTING,
            BreadcrumbItem { href: "/", "Home" }
            BreadcrumbItem { is_current: true, "Details" }
        }
    });

    for (html, variant) in [(default, "default"), (supporting, "supporting")] {
        // One trail and both items must receive the same variant.
        assert_eq!(
            html.matches(&format!("data-variant=\"{variant}\"")).count(),
            3,
            "{html}"
        );
        assert_eq!(html.matches("astryx-breadcrumb-item__slash").count(), 2);
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
        assert!(
            html.contains("aria-current=\"page\">Details</span>"),
            "{html}"
        );
    }
}

#[test]
fn five_level_path_preserves_order_destinations_and_one_static_current_page() {
    let html = render_element(rsx! {
        Breadcrumbs {
            BreadcrumbItem { href: "/", "Home" }
            BreadcrumbItem { href: "/products", "Products" }
            BreadcrumbItem { href: "/products/electronics", "Electronics" }
            BreadcrumbItem { href: "/products/electronics/phones", "Phones" }
            BreadcrumbItem { is_current: true, "iPhone 15 Pro" }
        }
    });

    assert_eq!(html.matches("<li ").count(), 5, "{html}");
    assert_eq!(html.matches("<a ").count(), 4, "{html}");
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{html}");
    let items: Vec<_> = html.split("<li ").skip(1).collect();
    for (item, href, label) in [
        (items[0], "/", "Home"),
        (items[1], "/products", "Products"),
        (items[2], "/products/electronics", "Electronics"),
        (items[3], "/products/electronics/phones", "Phones"),
    ] {
        assert!(item.contains(&format!("href=\"{href}\"")), "{item}");
        assert!(item.contains(&format!(">{label}</a>")), "{item}");
        assert!(!item.contains("aria-current="), "{item}");
    }
    assert!(
        items[4].contains("aria-current=\"page\">iPhone 15 Pro</span>"),
        "{html}"
    );
    assert!(!items[4].contains("<a "), "{html}");
}

#[test]
fn showcase_ancestors_are_links_and_current_page_is_static() {
    let html = render_element(rsx! {
        Breadcrumbs {
            BreadcrumbItem { href: "/", "Home" }
            BreadcrumbItem { href: "/projects", "Projects" }
            BreadcrumbItem { is_current: true, "My Project" }
        }
    });

    assert_eq!(html.matches("<li ").count(), 3, "{html}");
    assert_eq!(html.matches("<a ").count(), 2, "{html}");
    assert!(html.contains("href=\"/\""), "{html}");
    assert!(html.contains("href=\"/projects\""), "{html}");
    assert!(html.contains(">Home</a>"), "{html}");
    assert!(html.contains(">Projects</a>"), "{html}");
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{html}");
    assert!(
        html.contains("aria-current=\"page\">My Project</span>"),
        "{html}"
    );
}

#[test]
fn arbitrary_separator_nodes_and_rich_item_children_are_preserved() {
    let html = render_element(rsx! {
        Breadcrumbs { separator: rsx! { em { "Between levels" } },
            BreadcrumbItem { href: "/", strong { "Home" } }
            BreadcrumbItem { is_current: true, code { "Details" } }
        }
    });

    assert_eq!(
        html.matches("aria-hidden=\"true\"><em>Between levels</em></span>")
            .count(),
        2,
        "{html}"
    );
    assert!(!html.contains("astryx-breadcrumb-item__slash"), "{html}");
    assert!(html.contains("><strong>Home</strong></a>"), "{html}");
    assert!(
        html.contains("aria-current=\"page\"><code>Details</code></span>"),
        "{html}"
    );
}
