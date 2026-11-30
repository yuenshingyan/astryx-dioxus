use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, LinkProvider, LinkRenderProps, SideNavControlledCollapsible, SideNavItem,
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
        group.contains(" hidden") && group.contains(" inert"),
        "{group}"
    );
    assert!(rest.contains("/projects/roadmap"), "{rest}");
}
