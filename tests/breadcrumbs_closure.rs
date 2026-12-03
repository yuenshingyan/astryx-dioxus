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
