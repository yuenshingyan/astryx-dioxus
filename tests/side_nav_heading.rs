use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    LinkProvider, LinkRenderProps, NavHeadingMenuItem, SideNav, SideNavControlledCollapsible,
    SideNavHeading,
};

#[test]
fn static_and_whole_link_use_native_roots() {
    let html = render_element(
        rsx! { SideNavHeading { heading: "Analytics", superheading: "Acme", subheading: "Production" } },
    );
    assert!(html.starts_with("<div") && !html.contains("<a "), "{html}");
    assert!(
        html.contains("<span class=\"astryx-side-nav-heading__title\">Analytics</span>")
            && !html.contains("role=\"heading\""),
        "{html}"
    );
    let html = render_element(rsx! {
        SideNav { label: "Analytics navigation",
            header: rsx! {
                SideNavHeading { id: "heading", heading: "Analytics", heading_href: "/analytics",
                    icon: rsx! { svg { "aria-hidden": "true" } },
                }
            },
            a { href: "/reports", "Reports" }
        }
    });
    let header = html
        .split_once("class=\"astryx-side-nav__scrollable\"")
        .unwrap()
        .0;
    assert!(
        header.contains("class=\"astryx-side-nav__top\"><a ")
            && header.contains("href=\"/analytics\"")
            && header.contains("id=\"heading\"")
            && header.contains("<svg")
            && header.contains("Analytics</span></span></a>"),
        "{html}"
    );
}

#[test]
fn trailing_action_is_not_inside_the_link() {
    let html = render_element(
        rsx! { SideNavHeading { heading: "Analytics", heading_href: "/analytics",
            header_end_content: rsx! { button { "Settings" } }
        } },
    );
    assert!(
        html.starts_with("<div")
            && html.contains("</a><span class=\"astryx-side-nav-heading__end\"><button"),
        "{html}"
    );
}

#[test]
fn initially_collapsed_whole_link_excludes_the_end_action() {
    let html = render_element(rsx! { CollapsedWholeLink {} });
    let (rail, _) = html.split_once('>').unwrap();
    assert!(rail.contains("data-collapsed=\"true\""), "{html}");
    let (link, _) = html.split_once("</a>").unwrap();
    assert!(link.contains("href=\"/analytics\""), "{html}");
    assert!(link.contains("aria-label=\"Analytics\""), "{html}");
    assert!(link.contains("Mark"), "{html}");
    assert!(!html.contains("astryx-side-nav-heading__end"), "{html}");
    assert!(!html.contains("Settings"), "{html}");
}

#[component]
fn CollapsedWholeLink() -> Element {
    let collapse = SideNavControlledCollapsible {
        is_collapsed: true,
        on_collapsed_change: EventHandler::new(|_| {}),
    };
    rsx! {
        SideNav { collapsible: collapse,
            header: rsx! {
                SideNavHeading { heading: "Analytics", heading_href: "/analytics",
                    icon: rsx! { span { "Mark" } },
                    header_end_content: rsx! { button { "Settings" } },
                }
            },
            children: VNode::empty(),
        }
    }
}

#[test]
fn separate_destinations_do_not_nest_links() {
    let html = render_element(rsx! {
        SideNavHeading { heading: "Analytics", heading_href: "/analytics", icon: rsx! { "Mark" },
            superheading: "Acme", superheading_href: "/acme",
            subheading: "Production", subheading_href: "/production",
            header_end_content: rsx! { button { "Settings" } },
        }
    });
    assert!(html.starts_with("<div"), "{html}");
    let destinations = ["/analytics", "/acme", "/analytics", "/production"];
    assert_eq!(html.matches("</a>").count(), destinations.len(), "{html}");
    for (segment, destination) in html.split("</a>").zip(destinations) {
        assert_eq!(segment.matches("<a ").count(), 1, "{html}");
        assert!(
            segment.contains(&format!("href=\"{destination}\"")),
            "{html}"
        );
        assert!(!segment.contains("<button"), "{html}");
    }
    assert!(html.contains("aria-label=\"Analytics\">Mark</a>"), "{html}");
}

#[test]
fn menu_has_one_named_menu_and_a_separate_chevron_after_end_content() {
    let html = render_element(rsx! {
        SideNavHeading { heading: "Analytics", id: "analytics", heading_href: "/analytics",
            superheading: "Suite", superheading_href: "/suite", icon: rsx! { "Mark" },
            header_end_content: rsx! { button { "Manage" } },
            menu: rsx! { NavHeadingMenuItem { label: rsx! { "Reports" }, href: "/reports" } },
        }
    });
    let (row, panel) = html.split_once("popover=\"manual\"").unwrap();
    assert!(
        row.contains("id=\"analytics\"") && row.contains("aria-expanded=\"false\""),
        "{html}"
    );
    assert!(
        row.contains("aria-label=\"Analytics, Open menu\""),
        "{html}"
    );
    let text = row.find("astryx-side-nav-heading__text").unwrap();
    let end = row.find("astryx-side-nav-heading__end").unwrap();
    let chevron = row.find("astryx-side-nav-heading__chevron").unwrap();
    assert!(text < end && end < chevron, "{html}");
    assert_eq!(row.matches("<a ").count(), 3, "{html}");
    assert!(
        !html.contains("role=\"dialog\"") && !html.contains("aria-modal"),
        "{html}"
    );
    assert_eq!(panel.matches("role=\"menu\"").count(), 1, "{html}");
    assert!(
        panel.contains("aria-label=\"Analytics\"")
            && panel.contains("aria-label=\"Analytics, Close menu\"")
            && panel.contains("role=\"menuitem\""),
        "{html}"
    );
}

#[test]
fn empty_menu_preserves_the_whole_heading_link() {
    let html = render_element(rsx! {
        SideNavHeading { heading: "Analytics", heading_href: "/analytics",
            menu: rsx! { if false { NavHeadingMenuItem { label: rsx! { "Reports" } } } },
        }
    });
    assert!(
        html.starts_with("<a ") && html.ends_with("</a>") && !html.contains("popover"),
        "{html}"
    );
}

#[test]
fn empty_destinations_do_not_create_or_split_links() {
    let html = render_element(rsx! {
        SideNavHeading { heading: "Analytics", heading_href: "",
            superheading: "Acme", superheading_href: "", subheading: "Production", subheading_href: "",
        }
    });
    assert!(html.starts_with("<div") && !html.contains("<a "), "{html}");
    let html = render_element(rsx! {
        SideNavHeading { heading: "Analytics", heading_href: "/analytics",
            superheading: "Acme", superheading_href: "", subheading: "Production", subheading_href: "",
            header_end_content: rsx! { if false { button { "Settings" } } },
        }
    });
    assert!(html.starts_with("<a ") && html.ends_with("</a>"), "{html}");
    assert_eq!(html.matches("<a ").count(), 1, "{html}");
    assert!(
        html.contains("href=\"/analytics\"") && !html.contains("href=\"\""),
        "{html}"
    );
}

#[test]
fn only_whole_and_icon_links_use_the_heading_renderer_override() {
    let html = render_element(rsx! { RendererCases {} });
    assert_eq!(
        html.matches("data-router=\"explicit\"").count(),
        2,
        "{html}"
    );
    assert_eq!(
        html.matches("data-router=\"provider\"").count(),
        3,
        "{html}"
    );
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 2, "{html}");
    assert!(!html.contains("javascript:"), "{html}");
}

#[component]
fn RendererCases() -> Element {
    let provider = |props: LinkRenderProps| {
        rsx! { a { href: props.href, "data-router": "provider", ..props.attributes, {props.children} } }
    };
    let explicit = |props: LinkRenderProps| {
        rsx! { a { href: props.href, "data-router": "explicit", ..props.attributes, {props.children} } }
    };
    rsx! {
        LinkProvider { component: provider,
            SideNavHeading { heading: "Whole", heading_href: "/whole", render_link: explicit }
            SideNavHeading { heading: "Split", heading_href: "/product", render_link: explicit,
                icon: rsx! { "Mark" }, superheading: "Suite", superheading_href: "/suite",
                subheading: "Account", subheading_href: "/account",
            }
            SideNavHeading { heading: "Blocked whole", heading_href: "javascript:blocked()", render_link: explicit }
            SideNavHeading { heading: "Static title", superheading: "Blocked line", superheading_href: "javascript:blocked()" }
        }
    }
}
