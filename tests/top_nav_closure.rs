use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{TopNav, TopNavItem, TopNavMenu, TopNavMenuItemData};

#[path = "../examples/showcase/top_nav.rs"]
mod showcase;

fn render_recipes() -> String {
    let mut dom = VirtualDom::new(showcase::TopNavExamples);
    dom.rebuild_in_place();
    render(&dom)
}

fn navigation<'a>(html: &'a str, label: &str) -> &'a str {
    html.split_once(&format!("aria-label=\"{label}\""))
        .expect("named navigation")
        .1
        .split_once("</nav>")
        .expect("closed navigation")
        .0
}

#[test]
fn centered_recipe_places_selected_links_between_heading_and_end_controls() {
    let html = render_recipes();
    assert!(html.contains("TopNav — Centered Navigation"), "{html}");
    let nav = navigation(&html, "Centered navigation");
    let leading = nav.split_once("astryx-top-nav__center").expect("center");
    assert!(leading.0.contains("My App"), "{nav}");
    let (links, end) = leading.1.split_once("astryx-top-nav__end").expect("end");
    assert!(links.contains("aria-current=\"page\""), "{links}");
    assert_eq!(links.matches("<a ").count(), 3, "{links}");
    assert!(links.find("Home") < links.find("Products"), "{links}");
    assert!(links.find("Products") < links.find("About"), "{links}");
    assert!(end.contains("data-balanced=\"true\""), "{end}");
    for label in ["Search", "Profile"] {
        assert!(end.contains(&format!("aria-label=\"{label}\"")), "{end}");
    }
    assert_eq!(end.matches("<button ").count(), 2, "{end}");
}

#[test]
fn enterprise_recipe_keeps_icon_links_and_primary_upgrade_in_separate_slots() {
    let html = render_recipes();
    assert!(html.contains("TopNav — Enterprise Dashboard"), "{html}");
    let nav = navigation(&html, "Enterprise dashboard navigation");
    let (start, end) = nav.split_once("astryx-top-nav__end").expect("end");
    assert!(start.contains("My App"), "{start}");
    assert!(
        start.contains("Dashboard") && start.contains("Reports"),
        "{start}"
    );
    assert!(start.contains("aria-current=\"page\""), "{start}");
    assert_eq!(start.matches("<svg").count(), 3, "{start}");
    for label in ["Search", "Notifications"] {
        assert!(end.contains(&format!("aria-label=\"{label}\"")), "{end}");
    }
    assert!(end.contains("astryx-button--primary"), "{end}");
    assert!(end.contains("Upgrade"), "{end}");
    assert!(!nav.contains("astryx-top-nav__center"), "{nav}");
}

#[test]
fn multiple_dropdown_recipe_keeps_two_independent_named_popups_and_pricing() {
    let html = render_recipes();
    assert!(html.contains("TopNav — Multiple Dropdowns"), "{html}");
    let nav = navigation(&html, "Products and resources");
    assert_eq!(nav.matches("aria-haspopup=\"menu\"").count(), 2, "{nav}");
    assert_eq!(nav.matches("aria-expanded=\"false\"").count(), 2, "{nav}");
    assert_eq!(nav.matches("role=\"menu\"").count(), 2, "{nav}");
    assert_eq!(nav.matches("role=\"menuitem\"").count(), 5, "{nav}");
    let controls = nav
        .split("aria-controls=\"")
        .skip(1)
        .map(|suffix| suffix.split_once('"').expect("control id").0)
        .collect::<Vec<_>>();
    assert_eq!(controls.len(), 2, "{nav}");
    assert_ne!(controls[0], controls[1], "peers must own distinct panels");
    for id in controls {
        assert!(nav.contains(&format!("id=\"{id}\"")), "{nav}");
        assert!(
            nav.contains(&format!("aria-labelledby=\"{id}-trigger\"")),
            "{nav}"
        );
    }
    let labels = [
        "Products",
        "Analytics",
        "Track behavior",
        "Security",
        "Enterprise protection",
        "Resources",
        "Documentation",
        "API Reference",
        "Community Forum",
        "Pricing",
    ];
    let positions = labels.map(|label| nav.find(label).expect("recipe content"));
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{nav}");
    assert!(!nav.contains("astryx-top-nav__end"), "{nav}");
}

#[test]
fn logo_recipe_keeps_brand_in_one_link_and_profile_in_end_slot() {
    let html = render_recipes();
    assert!(html.contains("TopNav — With Logo"), "{html}");
    let nav = navigation(&html, "Workspace navigation");
    let (heading, rest) = nav.split_once("astryx-top-nav__start").expect("start");
    assert_eq!(heading.matches("<a ").count(), 1, "{heading}");
    assert!(heading.contains("href=\"#top-nav-with-logo\""), "{heading}");
    let brand = heading.split_once("<a ").expect("brand link").1;
    let brand = brand.split_once("</a>").expect("closed brand link").0;
    assert!(
        brand.contains("<svg") && brand.contains("My App"),
        "{brand}"
    );
    assert!(brand.contains("aria-hidden=\"true\""), "{brand}");
    assert!(!brand.contains("<button"), "{brand}");
    let (links, end) = rest.split_once("astryx-top-nav__end").expect("end");
    assert_eq!(links.matches("<a ").count(), 3, "{links}");
    assert_eq!(links.matches("aria-current=\"page\"").count(), 1, "{links}");
    let positions =
        ["Overview", "Analytics", "Reports"].map(|label| links.find(label).expect("destination"));
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{links}"
    );
    assert_eq!(end.matches("<button ").count(), 1, "{end}");
    assert!(end.contains("aria-label=\"Profile\""), "{end}");
    assert!(end.contains("astryx-button--ghost"), "{end}");
    assert!(end.contains("<svg"), "{end}");
}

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
