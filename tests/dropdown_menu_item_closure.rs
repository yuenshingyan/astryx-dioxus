use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{DropdownMenuItem, DropdownMenuItemTarget, DropdownMenuItemVariant};

#[test]
fn omitted_props_render_enabled_default_action_with_default_close_policy() {
    let html = render_element(rsx! { DropdownMenuItem { label: "Edit" } });
    assert!(html.contains("role=\"menuitem\""));
    assert!(html.contains("data-variant=\"default\""));
    assert!(!html.contains("aria-disabled="));
    assert!(!html.contains("href="));
    assert!(!html.contains("data-astryx-menu-keep-open="));
}

#[test]
fn destructive_in_place_action_preserves_description_and_icon() {
    let html = render_element(rsx! {
        DropdownMenuItem {
            label: "Delete", description: Some("Cannot be undone".into()),
            icon: rsx! { svg { "data-test-icon": "delete" } },
            variant: DropdownMenuItemVariant::Destructive,
            has_close_on_select: false,
        }
    });
    assert!(html.contains("data-variant=\"destructive\""));
    assert!(html.contains("data-astryx-menu-keep-open=\"true\""));
    assert!(html.contains("Cannot be undone"));
    assert!(html.contains("data-test-icon=\"delete\""));
}

#[test]
fn destinations_reflect_targets_and_merge_new_tab_safety_tokens() {
    for target in [
        DropdownMenuItemTarget::SameTab,
        DropdownMenuItemTarget::NewTab,
    ] {
        let html = render_element(rsx! {
            DropdownMenuItem {
                label: "Calendar", href: "#calendar", target,
                rel: "external OpEnEr NOOPENER noreferrer external-extra",
            }
        });
        assert!(html.starts_with("<a "), "{html}");
        assert!(html.contains("href=\"#calendar\""));
        match target {
            DropdownMenuItemTarget::SameTab => {
                assert!(html.contains("target=\"_self\""));
                assert!(
                    html.contains("rel=\"external OpEnEr NOOPENER noreferrer external-extra\"")
                );
            }
            DropdownMenuItemTarget::NewTab => {
                assert!(html.contains("target=\"_blank\""));
                assert!(html.contains("rel=\"external external-extra noopener noreferrer\""));
            }
        }
    }
    let html = render_element(rsx! {
        DropdownMenuItem { label: "Calendar", href: "#calendar" }
    });
    assert!(html.contains("target=\"_self\""));
}

#[test]
fn disabled_destinations_remove_address_target_and_relationship() {
    for target in [
        DropdownMenuItemTarget::SameTab,
        DropdownMenuItemTarget::NewTab,
    ] {
        let html = render_element(rsx! {
            DropdownMenuItem {
                label: "Calendar", href: "#calendar", target, rel: "external",
                is_disabled: true,
            }
        });
        assert!(html.starts_with("<a "), "{html}");
        assert!(html.contains("aria-disabled=\"true\""));
        assert!(html.contains("tabindex=\"-1\""));
        assert!(!html.contains(" href="));
        assert!(!html.contains(" target="));
        assert!(!html.contains(" rel="));
    }
}
