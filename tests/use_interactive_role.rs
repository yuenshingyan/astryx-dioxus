use astryx_dioxus::{InteractiveRole, InteractiveRoleProvider, Token, use_interactive_role};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/use_interactive_role.rs"]
mod showcase;

use showcase::UseInteractiveRoleHookUsage;

#[component]
fn RoleProbe(
    id: &'static str,
    #[props(default)] has_href: bool,
    #[props(default)] has_onclick: bool,
    #[props(default)] is_disabled: bool,
) -> Element {
    let role = match use_interactive_role(has_href, has_onclick, is_disabled) {
        InteractiveRole::Link => "link",
        InteractiveRole::Button => "button",
        InteractiveRole::Inert => "inert",
    };
    rsx! { span { id, "data-resolved-role": role } }
}

fn opening_tag<'a>(html: &'a str, id: &str) -> &'a str {
    let id_attribute = format!(r#" id="{id}""#);
    html.split('<')
        .filter_map(|node| node.split_once('>'))
        .map(|(opening, _)| opening)
        .find(|opening| opening.contains(&id_attribute))
        .unwrap_or_else(|| panic!("missing {id}: {html}"))
}

#[test]
fn destination_then_handler_then_nearest_trigger_then_inert() {
    fn cases() -> Element {
        rsx! {
            RoleProbe { id: "absent" }
            RoleProbe { id: "href", has_href: true }
            RoleProbe { id: "handler", has_onclick: true }
            RoleProbe { id: "disabled-href", has_href: true, is_disabled: true }
            InteractiveRoleProvider { role: InteractiveRole::Link,
                RoleProbe { id: "inherited-link" }
                RoleProbe { id: "handler-over-context", has_onclick: true }
                RoleProbe { id: "disabled-href-with-handler", has_href: true, has_onclick: true, is_disabled: true }
                InteractiveRoleProvider { role: InteractiveRole::Button,
                    RoleProbe { id: "nearest-context" }
                    RoleProbe { id: "href-over-handler-and-context", has_href: true, has_onclick: true }
                    RoleProbe { id: "disabled-href-with-context", has_href: true, is_disabled: true }
                }
                InteractiveRoleProvider { role: InteractiveRole::Inert,
                    RoleProbe { id: "inert-context" }
                }
                InteractiveRoleProvider { role: None,
                    RoleProbe { id: "cleared-context" }
                }
            }
        }
    }

    let mut dom = VirtualDom::new(cases);
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, role) in [
        ("absent", "inert"),
        ("href", "link"),
        ("handler", "button"),
        ("disabled-href", "inert"),
        ("inherited-link", "link"),
        ("handler-over-context", "button"),
        ("disabled-href-with-handler", "button"),
        ("nearest-context", "button"),
        ("href-over-handler-and-context", "link"),
        ("disabled-href-with-context", "button"),
        ("inert-context", "inert"),
        ("cleared-context", "inert"),
    ] {
        assert!(
            opening_tag(&html, id).contains(&format!(r#"data-resolved-role="{role}""#)),
            "expected {id} to resolve to {role}: {html}"
        );
    }
}

#[test]
fn disabled_token_with_href_and_click_renders_a_button_without_a_destination() {
    fn cases() -> Element {
        rsx! {
            Token { id: "enabled-token", label: "Enabled destination", href: "#enabled", on_click: |_| {} }
            Token { label: "Disabled action", href: "#disabled", on_click: |_| {}, is_disabled: true }
        }
    }

    let mut dom = VirtualDom::new(cases);
    dom.rebuild_in_place();
    let html = render(&dom);
    let anchor = opening_tag(&html, "enabled-token");
    assert_eq!(anchor.split_ascii_whitespace().next(), Some("a"));
    assert!(anchor.contains(r##"href="#enabled""##), "{html}");
    assert_eq!(html.matches("<a ").count(), 1, "{html}");
    assert!(!html.contains("#disabled"), "{html}");

    let (_, button) = html.split_once("<button ").expect("missing action button");
    let (attributes, content) = button.split_once('>').expect("missing end of button tag");
    assert!(attributes.contains(r#"type="button""#), "{html}");
    assert!(attributes.contains(r#"aria-disabled="true""#), "{html}");
    assert!(!attributes.contains("href="), "{html}");
    assert!(
        content
            .split_once("</button>")
            .unwrap()
            .0
            .contains("Disabled action")
    );
}

#[test]
fn named_example_renders_an_anchor_two_buttons_and_plain_content() {
    let mut dom = VirtualDom::new(UseInteractiveRoleHookUsage);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("useInteractiveRole — One Tile, Four Roles"));
    for (id, tag, attribute) in [
        ("link", "a", Some(r##"href="#interactive-role-details""##)),
        ("action", "button", Some(r#"type="button""#)),
        ("trigger", "button", Some(r#"type="button""#)),
        ("inert", "span", None),
    ] {
        let control = opening_tag(&html, &format!("interactive-role-{id}"));
        assert_eq!(control.split_ascii_whitespace().next(), Some(tag), "{id}");
        if let Some(attribute) = attribute {
            assert!(control.contains(attribute), "{control}");
        }
        if id == "inert" {
            assert!(!control.contains("tabindex") && !control.contains("role="));
        }
    }
}
