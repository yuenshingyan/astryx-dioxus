use std::any::TypeId;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ContextMenuItem, ContextMenuItemProps, DropdownMenuItem, DropdownMenuItemTarget,
};

#[test]
fn alias_uses_shared_props_and_renders_a_single_action_target() {
    fn component_type<T: 'static>(_: T) -> TypeId {
        TypeId::of::<T>()
    }

    // Function items have distinct types, even wrappers with identical signatures.
    assert_eq!(
        component_type(ContextMenuItem),
        component_type(DropdownMenuItem),
    );
    let props = ContextMenuItemProps::builder()
        .label("Copy title")
        .has_close_on_select(false)
        .end_content(rsx! { span { "Title only" } })
        .build();
    let html = render_element(rsx! { DropdownMenuItem { ..props } });
    assert!(html.starts_with("<div"), "{html}");
    for expected in [
        "role=\"menuitem\"",
        "tabindex=\"-1\"",
        "data-variant=\"default\"",
        "data-astryx-menu-keep-open=\"true\"",
        "Copy title",
        "Title only",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("tabindex=").count(), 1, "{html}");
    assert!(!html.contains("aria-disabled") && !html.contains("<button"));
}

#[test]
fn native_destinations_keep_the_anchor_but_remove_a_disabled_url() {
    let html = render_element(rsx! {
        ContextMenuItem { id: "open", role: "link", tabindex: "0", label: "Open details",
            href: "#details".to_owned(), target: DropdownMenuItemTarget::NewTab,
        }
    });
    let root = html.split('>').next().expect("anchor opening tag");
    assert!(root.starts_with("<a "), "{root}");
    for expected in [
        "id=\"open\"",
        "role=\"menuitem\"",
        "tabindex=\"-1\"",
        "href=\"#details\"",
        "target=\"_blank\"",
        "rel=\"noopener noreferrer\"",
    ] {
        assert!(root.contains(expected), "missing {expected}: {root}");
    }
    assert!(!root.contains("data-astryx-menu-keep-open"));
    assert!(!root.contains("role=\"link\"") && !root.contains("tabindex=\"0\""));

    let html = render_element(rsx! {
        ContextMenuItem { label: "Unavailable", href: "#details".to_owned(), is_disabled: true }
    });
    let root = html.split('>').next().expect("disabled anchor opening tag");
    assert!(root.starts_with("<a ") && root.contains("aria-disabled=\"true\""));
    assert!(!root.contains("href=") && !root.contains("target=") && !root.contains("rel="));
}
