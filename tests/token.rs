use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    InteractiveRole, InteractiveRoleProvider, LinkProvider, LinkRenderProps, Token, TokenColor,
    TokenSize,
};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn default_metadata_is_static_and_preserves_slot_order() {
    let html = render_app(|| {
        rsx! {
            Token { label: "example.com", description: "Project domain",
                icon: rsx! { span { "Domain icon" } },
                end_content: rsx! { span { "12 results" } }, on_remove: |_| {},
            }
        }
    });
    assert!(html.starts_with("<span "), "{html}");
    for attr in [
        "data-size=\"md\"",
        "data-color=\"default\"",
        "aria-description=\"Project domain\"",
        "dir=\"ltr\"",
    ] {
        assert!(html.contains(attr), "{html}");
    }
    assert!(!html.contains("data-disabled") && !html.contains("__label--hidden"));
    assert_eq!(html.matches("<button ").count(), 1, "{html}");
    let icon = html.find("Domain icon").expect(&html);
    let label = html.find(">example.com</span>").expect(&html);
    let end = html.find("12 results").expect(&html);
    let remove = html.find("aria-label=\"Remove example.com\"").expect(&html);
    assert!(icon < label && label < end && end < remove, "{html}");
}

#[test]
fn built_in_size_and_color_matrix_preserves_static_hidden_and_disabled_states() {
    for (size, identifier) in [
        (TokenSize::Small, "sm"),
        (TokenSize::Medium, "md"),
        (TokenSize::Large, "lg"),
    ] {
        for color in [
            TokenColor::DEFAULT,
            TokenColor::RED,
            TokenColor::ORANGE,
            TokenColor::YELLOW,
            TokenColor::GREEN,
            TokenColor::TEAL,
            TokenColor::CYAN,
            TokenColor::BLUE,
            TokenColor::PURPLE,
            TokenColor::PINK,
            TokenColor::GRAY,
        ] {
            for is_disabled in [false, true] {
                for is_label_hidden in [false, true] {
                    let tone = color.as_str().to_owned();
                    let html = render_element(rsx! {
                        Token { label: "@alice", size, color: color.clone(),
                            is_disabled, is_label_hidden,
                        }
                    });
                    assert!(html.starts_with("<span "), "{html}");
                    assert!(
                        html.contains(&format!("data-size=\"{identifier}\"")),
                        "{html}"
                    );
                    assert!(html.contains(&format!("data-color=\"{tone}\"")), "{html}");
                    assert_eq!(html.contains("data-disabled=\"disabled\""), is_disabled);
                    assert_eq!(
                        html.contains("astryx-token__label--hidden"),
                        is_label_hidden
                    );
                    assert!(html.contains(">@alice</span>"), "{html}");
                    assert!(!html.contains("<button") && !html.contains("<a "), "{html}");
                    assert!(!html.contains("tabindex=") && !html.contains("data-interactive="));
                }
            }
        }
    }
}

#[test]
fn plain_default_token_has_no_implicit_action_or_remove_control() {
    let html = render_element(rsx! { Token { label: "Metadata" } });
    assert!(html.starts_with("<span "), "{html}");
    assert!(html.contains("data-size=\"md\"") && html.contains("data-color=\"default\""));
    assert!(!html.contains("data-disabled") && !html.contains("__label--hidden"));
    assert!(!html.contains("<button") && !html.contains("<a ") && !html.contains("tabindex="));
}

#[test]
fn link_provider_receives_only_enabled_safe_destinations() {
    let html = render_app(|| {
        rsx! {
            LinkProvider { component: Callback::new(|props: LinkRenderProps| rsx! {
                a { href: props.href, "data-router": "true", ..props.attributes, {props.children} }
            }),
                Token { label: "Reference", href: "/reference" }
                Token { label: "Filters", href: "/filters", on_remove: |_| {} }
                Token { label: "Disabled", href: "/disabled", is_disabled: true }
                Token { label: "Blocked", href: "javascript:run()", on_remove: |_| {} }
            }
        }
    });
    assert_eq!(html.matches("data-router=\"true\"").count(), 2, "{html}");
    assert!(
        html.contains("href=\"/reference\"") && html.contains("href=\"/filters\""),
        "{html}"
    );
    assert!(
        !html.contains("/disabled") && !html.contains("javascript:"),
        "{html}"
    );
}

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
    let html = render_app(|| {
        rsx! {
            Token { label: "@alice", is_label_hidden: true, description: "View profile",
                on_click: |_| {},
            }
            Token { label: "C++", href: "#language", description: "View language",
                aria_label: "C++ reference", on_remove: |_| {},
            }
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
