use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{BadgeVariant, ChatComposerToken, ChatComposerTokenElement};

#[test]
fn preserves_serialized_value_and_owns_editability() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatComposerTokenElement {
                token: ChatComposerToken::badge("@ada#2", "Ada", Some(BadgeVariant::BLUE), Some(rsx! { span { "✦" } })),
                class: "example-token", style: "margin-inline:2px", id: "person-token", contenteditable: "true",
                "data-astryx-token": "wrong-marker", "data-astryx-token-value": "wrong-value",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "data-astryx-token=\"\"",
        "data-astryx-token-value=\"@ada#2\"",
        "contenteditable=\"false\"",
        "example-token",
        "margin-inline:2px",
        "person-token",
        "data-variant=\"blue\"",
        "✦",
        "Ada",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
    assert!(
        !html.contains("wrong") && !html.contains("role=") && !html.contains("tabindex"),
        "{html}"
    );
}

#[test]
fn structured_token_uses_badge_default_when_variant_is_omitted() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatComposerTokenElement { token: ChatComposerToken::badge("@ada", "Ada", None, None) }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-variant=\"neutral\""), "{html}");
    assert!(html.contains("data-astryx-token-value=\"@ada\""), "{html}");
    assert!(html.contains(">Ada</span>"), "{html}");
}

#[test]
fn structured_token_reflects_each_documented_badge_variant() {
    for (variant, name) in [
        (BadgeVariant::NEUTRAL, "neutral"),
        (BadgeVariant::INFO, "info"),
        (BadgeVariant::SUCCESS, "success"),
        (BadgeVariant::WARNING, "warning"),
        (BadgeVariant::ERROR, "error"),
        (BadgeVariant::BLUE, "blue"),
        (BadgeVariant::CYAN, "cyan"),
        (BadgeVariant::GREEN, "green"),
        (BadgeVariant::ORANGE, "orange"),
        (BadgeVariant::PINK, "pink"),
        (BadgeVariant::PURPLE, "purple"),
        (BadgeVariant::RED, "red"),
        (BadgeVariant::TEAL, "teal"),
        (BadgeVariant::YELLOW, "yellow"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |variant| {
                rsx! { ChatComposerTokenElement {
                    token: ChatComposerToken::badge("@ada", "Ada", Some(variant), None),
                } }
            },
            variant,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let badge = html
            .split('<')
            .filter_map(|chunk| chunk.split_once('>').map(|(tag, _)| tag))
            .find(|tag| tag.starts_with("span ") && tag.contains("class=\"astryx-badge "))
            .expect("delegated Badge span");
        assert!(
            badge.contains(&format!("data-variant=\"{name}\"")),
            "{html}"
        );
        assert_eq!(html.matches("data-variant=").count(), 1, "{html}");
        assert!(html.contains("data-astryx-token-value=\"@ada\""), "{html}");
    }
}

#[test]
fn standalone_custom_token_keeps_serialized_value_separate_from_its_content() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatComposerTokenElement {
                token: ChatComposerToken::Custom {
                    value: "#design".into(),
                    render: Callback::new(|()| rsx! { strong { "Design" } }),
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "data-astryx-token=\"\"",
        "data-astryx-token-value=\"#design\"",
        "contenteditable=\"false\"",
        "<strong>Design</strong>",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
    assert!(!html.contains("data-variant"), "{html}");
}
