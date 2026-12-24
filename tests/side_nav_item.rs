use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, LinkProvider, LinkRenderProps, SideNav, SideNavControlledCollapsible,
    SideNavItem, SideNavItemCollapsible, SizeProvider,
};

#[test]
fn selected_link_uses_router_and_disabled_item_is_a_button() {
    let mut dom = VirtualDom::new(|| {
        let router = |props: LinkRenderProps| rsx! { a { href: props.href, "data-router": "yes", ..props.attributes, {props.children} } };
        rsx! {
            LinkProvider { component: router,
                SideNavItem { label: "Inbox", href: "/inbox", is_selected: true, selected_icon: rsx! { "Filled" }, icon: rsx! { "Outline" } }
                SideNavItem { label: "Settings", href: "/settings", is_disabled: true }
                SideNavItem {
                    label: "Archive", href: "/archive", icon: rsx! { "Unselected outline" }, size: ElementSize::Large,
                    render_link: |props: LinkRenderProps| rsx! { a { href: props.href, "data-override": "yes", ..props.attributes, {props.children} } },
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-router=\"yes\"").count(), 1, "{html}");
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{html}");
    for fragment in [
        "Filled",
        "<button",
        "aria-disabled=\"true\"",
        "data-override=\"yes\"",
        "data-size=\"lg\"",
        "Unselected outline",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
    assert!(
        !html.contains("/settings") && !html.contains("Outline"),
        "{html}"
    );
}

#[test]
fn nesting_is_visible_and_not_disclosable_by_default_or_with_false() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SideNavItem { label: "A", href: "/a",
                SideNavItem { label: "Child", href: "/a/child" }
            }
            SideNavItem { label: "B", href: "/b", collapsible: false, size: ElementSize::Small,
                SideNavItem { label: "Child", href: "/b/child" }
            }
            SideNavItem { label: "Leaf", href: "/leaf", collapsible: true }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-size=\"md\"").count(), 4, "{html}");
    assert_eq!(html.matches("data-size=\"sm\"").count(), 1, "{html}");
    assert_eq!(html.matches("role=\"group\"").count(), 2, "{html}");
    for fragment in ["/a/child", "/b/child", "/leaf"] {
        assert!(html.contains(fragment), "{html}");
    }
    for attr in [
        "aria-expanded",
        "aria-controls",
        " hidden",
        " inert",
        "aria-disabled",
    ] {
        assert!(!html.contains(attr), "{html}");
    }
}

#[test]
fn linked_parent_places_toggle_and_actions_outside_primary_before_children() {
    let mut dom = VirtualDom::new(|| {
        let collapsible = SideNavControlledCollapsible {
            is_collapsed: true,
            on_collapsed_change: EventHandler::new(|_| {}),
        };
        rsx! {
            SideNavItem { label: "Projects", href: "/projects", collapsible,
                end_content: rsx! { span { "12" } },
                actions: rsx! { Button { label: "Rename" } },
                SideNavItem { label: "Roadmap", href: "/projects/roadmap" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (link, rest) = html.split_once("</a>").expect("primary destination");
    assert!(link.contains(">12</span>"), "{link}");
    assert!(
        !link.contains("<button") && !link.contains("aria-expanded"),
        "{link}"
    );
    let (toggle, rest) = rest.split_once("</button>").expect("separate toggle");
    assert!(
        toggle.contains("aria-label=\"Expand Projects\""),
        "{toggle}"
    );
    assert!(toggle.contains("aria-expanded=\"false\""), "{toggle}");
    let group_id = toggle
        .split_once("aria-controls=\"")
        .and_then(|(_, tail)| tail.split_once('"'))
        .expect("controlled group ID")
        .0;
    let (actions, rest) = rest.split_once("</button>").expect("secondary action");
    assert!(actions.contains("data-size=\"sm\""), "{actions}");
    assert!(actions.contains("Rename"), "{actions}");
    let group = rest
        .split('>')
        .find(|tag| tag.contains("role=\"group\""))
        .expect("children group");
    assert!(group.contains(&format!("id=\"{group_id}\"")), "{group}");
    assert!(group.contains("aria-label=\"Projects\""), "{group}");
    assert!(
        group.contains("aria-hidden=\"true\"")
            && group.contains("data-collapsed=\"true\"")
            && group.contains(" inert"),
        "{group}"
    );
    assert!(rest.contains("/projects/roadmap"), "{rest}");
    assert!(
        rest.contains("astryx-side-nav-item__children-inner"),
        "{rest}"
    );
}

#[test]
fn configured_uncontrolled_item_starts_closed_without_unmounting_its_children() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SideNavItem { label: "Configured", collapsible: SideNavItemCollapsible::Uncontrolled {
                default_is_collapsed: true,
                on_collapsed_change: Some(EventHandler::new(|_| {})),
            },
                SideNavItem { label: "Retained", href: "/retained" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(html.contains("data-collapsed=\"true\""), "{html}");
    assert!(
        html.contains("aria-hidden=\"true\"") && html.contains(" inert"),
        "{html}"
    );
    assert!(html.contains("/retained"), "{html}");
}

#[test]
fn omitted_item_size_is_medium_even_inside_a_small_control_context() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SizeProvider { size: ElementSize::Small,
                SideNavItem { label: "Default", href: "/default" }
                SideNavItem { label: "Small", href: "/small", size: ElementSize::Small }
                SideNavItem { label: "Large", href: "/large", size: ElementSize::Large }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for size in ["sm", "md", "lg"] {
        assert_eq!(
            html.matches(&format!("data-size=\"{size}\"")).count(),
            1,
            "{html}"
        );
    }
}

#[test]
fn rail_flyout_has_a_named_dialog_and_resets_collapse_and_depth_for_children() {
    let mut dom = VirtualDom::new(|| {
        let rail = SideNavControlledCollapsible {
            is_collapsed: true,
            on_collapsed_change: EventHandler::new(|_| {}),
        };
        rsx! {
            SideNav { collapsible: rail,
                SideNavItem { label: "Projects", icon: rsx! { svg {} },
                    actions: rsx! { Button { label: "Hidden action" } },
                    SideNavItem { label: "Roadmap", href: "/roadmap",
                        SideNavItem { label: "Milestone", href: "/milestone" }
                    }
                }
                SideNavItem { label: "No rail icon", selected_icon: rsx! { svg {} }, is_selected: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("role=\"dialog\""), "{html}");
    assert!(html.contains("aria-label=\"Projects submenu\""), "{html}");
    assert!(html.contains("data-placement=\"end\""), "{html}");
    assert!(html.contains("data-popover-autofocus=\"true\""), "{html}");
    assert!(
        html.contains("data-popover-light-dismiss=\"true\""),
        "{html}"
    );
    assert!(
        !html.contains("Hidden action") && !html.contains("No rail icon"),
        "{html}"
    );
    assert_eq!(html.matches("data-rail-item").count(), 1, "{html}");
    assert!(
        html.contains("/roadmap") && html.contains("/milestone"),
        "{html}"
    );
    assert_eq!(html.matches("--_side-nav-depth:1").count(), 1, "{html}");
}
