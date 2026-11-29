use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{InteractiveRole, InteractiveRoleProvider, Token, TokenColor, TokenSize};

#[test]
fn static_token_preserves_label_and_theme_identifiers() {
    let color = TokenColor::new("custom-blue").unwrap();
    let html = render_element(rsx! { Token { label: "مرحبا", color, size: TokenSize::Large } });
    for value in ["data-color=\"custom-blue\"", "data-size=\"lg\"", "مرحبا"] {
        assert!(html.contains(value), "{html}");
    }
    assert!(!html.contains("<button") && !html.contains("<a ") && !html.contains("dir="));
    assert!(TokenColor::new("bad color").is_err());
}

#[test]
fn disabled_link_and_remove_remain_separate_focusable_controls() {
    let mut dom = VirtualDom::new(
        || rsx! { Token { label: "Destination", href: "#destination", is_disabled: true, on_remove: |_| {} } },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains("</a>") && html.find("</a>") < html.find("<button"),
        "{html}"
    );
    assert!(html.contains("role=\"link\"") && html.contains("tabindex=\"0\""));
    assert!(!html.contains("href="));
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 2);
}

#[test]
fn hidden_link_label_names_the_link_without_including_end_content() {
    let html = render_element(rsx! {
        Token { label: "Inbox", href: "#inbox", is_label_hidden: true,
            end_content: rsx! { span { "12 unread" } },
        }
    });
    let (attributes, content) = html.split_once("<a ").unwrap().1.split_once('>').unwrap();
    assert!(attributes.contains("aria-label=\"Inbox\""), "{html}");
    assert!(
        content.contains("Inbox") && content.contains("12 unread"),
        "{html}"
    );
}

#[test]
fn wrapped_actions_expose_their_own_name_and_description() {
    let html = render_element(rsx! {
        Token { label: "@alice", is_label_hidden: true, description: "View profile",
            on_click: |_| {},
        }
        Token { label: "C++", href: "#language", description: "View language",
            aria_label: "C++ reference", on_remove: |_| {},
        }
    });
    let button = html
        .split_once("<button ")
        .unwrap()
        .1
        .split_once('>')
        .unwrap()
        .0;
    assert!(button.contains("aria-label=\"@alice\""), "{html}");
    assert!(
        button.contains("aria-description=\"View profile\""),
        "{html}"
    );
    let link = html.split_once("<a ").unwrap().1.split_once('>').unwrap().0;
    assert!(link.contains("aria-label=\"C++ reference\""), "{html}");
    assert!(
        link.contains("aria-description=\"View language\""),
        "{html}"
    );
    assert_eq!(html.matches("aria-description=\"View profile\"").count(), 2);
    assert_eq!(
        html.matches("aria-description=\"View language\"").count(),
        2
    );
}

#[test]
fn disabled_href_yields_to_the_inherited_button_role() {
    let html = render_element(rsx! {
        InteractiveRoleProvider { role: InteractiveRole::Button,
            Token { label: "Enabled destination", href: "#enabled" }
            Token { label: "Disabled trigger", href: "#disabled", is_disabled: true }
        }
    });
    assert_eq!(html.matches("<a ").count(), 1, "{html}");
    assert!(html.contains("href=\"#enabled\""), "{html}");
    assert!(!html.contains("href=\"#disabled\""), "{html}");
    assert!(html.contains("data-disabled=\"disabled\""), "{html}");

    let (_, button) = html.split_once("<button ").expect(&html);
    let (attributes, content) = button.split_once('>').expect(&html);
    assert!(attributes.contains("type=\"button\""), "{html}");
    assert!(attributes.contains("aria-disabled=\"true\""), "{html}");
    assert!(
        !attributes.split_whitespace().any(|attr| {
            attr == "disabled" || attr.starts_with("disabled=") || attr == "tabindex=\"-1\""
        }),
        "{html}"
    );
    assert!(
        content
            .split_once("</button>")
            .expect(&html)
            .0
            .contains("Disabled trigger"),
        "{html}"
    );
}
