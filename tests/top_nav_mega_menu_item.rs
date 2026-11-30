use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{TopNavMegaMenuItem, TopNavRenderMode, TopNavRenderProvider};

#[test]
fn static_and_link_forms_have_native_roots() {
    let html =
        render_element(rsx! { TopNavMegaMenuItem { title: "Storage", description: "Files" } });
    assert!(
        html.starts_with("<div ") && html.contains("Files") && !html.contains("tabindex"),
        "{html}"
    );
    let html = render_element(
        rsx! { TopNavMegaMenuItem { title: "Storage", href: "/files", tabindex: "-1" } },
    );
    assert!(
        html.starts_with("<a ")
            && html.contains("href=\"/files\"")
            && html.contains("tabindex=\"-1\""),
        "{html}"
    );
}

#[test]
fn drawer_context_keeps_rich_link_content_and_uses_native_action_rows() {
    let html = render_element(rsx! {
        TopNavRenderProvider { mode: TopNavRenderMode::Drawer,
            TopNavMegaMenuItem { title: "Storage", description: "Files", href: "/files",
                icon: rsx! { svg { "aria-hidden": "true" } }
            }
        }
    });
    assert!(
        html.starts_with("<a ") && html.contains("href=\"/files\""),
        "{html}"
    );
    assert!(
        html.contains("astryx-top-nav-mega-menu-item--drawer"),
        "{html}"
    );
    assert!(
        html.contains("astryx-top-nav-mega-menu-item__icon") && html.contains("Files"),
        "{html}"
    );

    let html = render_element(rsx! {
        TopNavRenderProvider { mode: TopNavRenderMode::Drawer,
            TopNavMegaMenuItem { title: "Dismiss navigation" }
        }
    });
    assert!(
        html.starts_with("<button ") && html.contains("type=\"button\""),
        "{html}"
    );
    assert!(
        !html.contains("__description") && !html.contains("__icon"),
        "{html}"
    );
}

#[test]
fn standalone_action_does_not_submit_forms() {
    let mut dom =
        VirtualDom::new(|| rsx! { TopNavMegaMenuItem { title: "Refresh", onclick: |_| {} } });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.starts_with("<button ") && html.contains("type=\"button\""),
        "{html}"
    );
}
