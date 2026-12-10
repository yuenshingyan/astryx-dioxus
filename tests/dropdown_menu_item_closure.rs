use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    DropdownMenuItem, DropdownMenuItemTarget, DropdownMenuItemVariant, LinkProvider,
    LinkRenderProps,
};

fn closure_link(props: LinkRenderProps) -> Element {
    rsx! {
        a {
            href: props.href, target: props.target, rel: props.rel, onclick: props.onclick,
            "data-closure-adapter": "true", ..props.attributes, {props.children}
        }
    }
}

#[test]
fn supporting_slots_are_optional_presentational_content_of_one_row() {
    let minimal = render_element(rsx! { DropdownMenuItem { label: "Archive" } });
    assert!(minimal.contains("Archive"));
    for slot in [
        "astryx-item__start",
        "astryx-item__description",
        "astryx-item__end",
    ] {
        assert!(!minimal.contains(slot), "unexpected {slot}: {minimal}");
    }

    for href in [None, Some("#archive".to_owned())] {
        let html = render_element(rsx! {
            DropdownMenuItem {
                label: "Archive", description: Some("Move to storage".into()), href,
                icon: rsx! { svg { "data-slot": "leading" } },
                end_content: rsx! { span { "data-slot": "trailing", "Ctrl+A" } },
            }
        });
        for expected in [
            "Archive",
            "Move to storage",
            "Ctrl+A",
            "astryx-item__start",
            "astryx-item__description",
            "astryx-item__end",
            "data-slot=\"leading\"",
            "data-slot=\"trailing\"",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        assert_eq!(html.matches("role=\"menuitem\"").count(), 1, "{html}");
        assert_eq!(html.matches("tabindex=").count(), 1, "{html}");
        assert!(html.contains("tabindex=\"-1\""));
        for control in [
            "<button",
            "<input",
            "<select",
            "<textarea",
            "contenteditable=",
        ] {
            assert!(!html.contains(control), "nested control {control}: {html}");
        }
        assert!(html.matches("<a ").count() <= 1, "nested anchor: {html}");
    }
}

#[test]
fn host_attributes_and_style_reach_action_native_and_provider_roots() {
    for (href, has_provider) in [
        (None, false),
        (Some("#archive".to_owned()), false),
        (Some("#archive".to_owned()), true),
    ] {
        // Converting the provider renderer into a Callback requires a Dioxus runtime.
        let mut dom = VirtualDom::new_with_props(
            |(href, has_provider): (Option<String>, bool)| {
                let row = rsx! {
                    DropdownMenuItem {
                        label: "Archive", href, id: "closure-row", class: "caller-row",
                        style: "font-weight: 600", "data-purpose": "archive", "aria-label": "Archive item",
                        role: "button", tabindex: "0",
                    }
                };
                if has_provider {
                    rsx! { LinkProvider { component: closure_link, {row} } }
                } else {
                    row
                }
            },
            (href, has_provider),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let root = html.split('>').next().expect("rendered root");
        for expected in [
            "role=\"menuitem\"",
            "tabindex=\"-1\"",
            "id=\"closure-row\"",
            "caller-row",
            "astryx-dropdown-menu-item",
            "style=\"font-weight: 600\"",
            "data-purpose=\"archive\"",
            "aria-label=\"Archive item\"",
        ] {
            assert!(
                root.contains(expected),
                "missing root input {expected}: {html}"
            );
        }
        assert!(!root.contains("role=\"button\""));
        assert!(!root.contains("tabindex=\"0\""));
        assert_eq!(root.contains("data-closure-adapter=\"true\""), has_provider);
        if has_provider {
            assert!(root.starts_with("<a "));
            assert!(root.contains("href=\"#archive\""));
        }
    }
}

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
