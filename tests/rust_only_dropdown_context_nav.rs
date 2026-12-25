use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ContextMenu, ContextMenuTriggerAs, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuSubMenu,
    DropdownMenuTriggerProps, NavHeadingMenu, NavHeadingMenuItem,
};

fn tag<'a>(html: &'a str, marker: &str) -> &'a str {
    html.split(['<', '>'])
        .find(|tag| tag.contains(marker))
        .expect("rendered tag")
}

fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    tag.split_once(&format!(" {name}=\""))
        .and_then(|(_, value)| value.split_once('"'))
        .expect("rendered attribute")
        .0
}

#[test]
fn custom_trigger_discloses_controlled_menu_and_keeps_disabled_rows_addressable() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DropdownMenu {
                is_menu_open: true,
                render_trigger: move |props: DropdownMenuTriggerProps| rsx! {
                    button { "data-testid": "custom-trigger", ..props.attributes(), "Actions" }
                },
                DropdownMenuCheckboxItem { label: "Pinned", value: true, is_disabled: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let trigger = tag(&html, "data-testid=\"custom-trigger\"");
    let panel = tag(&html, "data-menu-controlled=\"true\"");
    let row = tag(&html, "role=\"menuitemcheckbox\"");
    assert_eq!(attribute(trigger, "aria-expanded"), "true");
    assert_eq!(attribute(trigger, "aria-controls"), attribute(panel, "id"));
    assert_eq!(
        attribute(panel, "aria-labelledby"),
        attribute(trigger, "id")
    );
    assert_eq!(attribute(panel, "popover"), "manual");
    assert_eq!(attribute(row, "aria-disabled"), "true");
    assert_eq!(attribute(row, "aria-checked"), "true");
    assert_eq!(attribute(row, "tabindex"), "-1");
    assert_eq!(attribute(row, "data-astryx-menu-keep-open"), "true");
    assert!(
        !row.split_ascii_whitespace()
            .any(|attr| attr == "disabled" || attr.starts_with("disabled="))
    );
}

#[test]
fn inline_context_owns_a_separate_named_navigation_scope_and_submenu() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ContextMenu {
                label: "Document actions", trigger_as: ContextMenuTriggerAs::Span,
                menu_content: rsx! {
                    DropdownMenuSubMenu { id: "context-branch", label: "Open with",
                        NavHeadingMenuItem { label: rsx! { "Editor" } }
                    }
                },
                "Document"
            }
            NavHeadingMenu {
                "aria-label": "Project links",
                NavHeadingMenuItem { label: rsx! { "Settings" }, href: "/settings", is_disabled: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let trigger = tag(&html, "data-context-menu-disabled=");
    let context_rows = tag(&html, "aria-label=\"Document actions\"");
    let links = tag(&html, "aria-label=\"Project links\"");
    let branch = tag(&html, "id=\"context-branch\"");
    let submenu = tag(&html, "aria-labelledby=\"context-branch\"");
    let disabled_link = html
        .split(['<', '>'])
        .find(|tag| tag.starts_with("a ") && tag.contains("aria-disabled=\"true\""))
        .expect("disabled navigation anchor");
    assert!(trigger.starts_with("span "));
    assert_eq!(attribute(context_rows, "role"), "menu");
    assert_ne!(
        attribute(context_rows, "data-astryx-nav-menu-owner"),
        attribute(links, "data-astryx-nav-menu-owner")
    );
    assert_eq!(attribute(branch, "aria-controls"), attribute(submenu, "id"));
    assert_eq!(attribute(branch, "aria-expanded"), "false");
    assert_eq!(attribute(submenu, "popover"), "manual");
    assert!(!disabled_link.contains("href="));
}
