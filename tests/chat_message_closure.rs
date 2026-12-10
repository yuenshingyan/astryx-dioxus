use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageSender};

#[test]
fn explicit_density_and_sender_reach_article_and_bubble() {
    for (sender, sender_name) in [
        (ChatMessageSender::Assistant, "assistant"),
        (ChatMessageSender::User, "user"),
        (ChatMessageSender::System, "system"),
    ] {
        for (density, density_name) in [
            (ChatDensity::Compact, "compact"),
            (ChatDensity::Balanced, "balanced"),
            (ChatDensity::Spacious, "spacious"),
        ] {
            let html = render_element(rsx! {
                ChatMessage { sender, density,
                    ChatMessageBubble { "Caller content" }
                }
            });
            assert_eq!(
                html.matches(&format!("data-sender=\"{sender_name}\""))
                    .count(),
                2,
                "{html}"
            );
            assert_eq!(
                html.matches(&format!("data-density=\"{density_name}\""))
                    .count(),
                2,
                "{html}"
            );
            assert!(html.contains("Caller content"), "{html}");
        }
    }
}

#[test]
fn standalone_density_defaults_to_balanced_for_article_and_descendant() {
    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant,
            ChatMessageBubble { "Default density" }
        }
    });
    assert_eq!(
        html.matches("data-density=\"balanced\"").count(),
        2,
        "{html}"
    );
}

#[test]
fn first_and_last_child_independently_determine_caller_slot_ownership() {
    for is_first_raw in [false, true] {
        for is_last_raw in [false, true] {
            let html = render_element(rsx! {
                ChatMessage { sender: ChatMessageSender::Assistant,
                    avatar: rsx! { span { "Caller avatar" } },
                    name: is_first_raw.then(|| rsx! { "Wrapper name" }),
                    metadata: is_last_raw.then(|| rsx! { "Wrapper metadata" }),
                    if is_first_raw {
                        img { src: "/caller-image.png", alt: "Caller image" }
                    } else {
                        ChatMessageBubble { name: rsx! { "Bubble name" }, "First bubble" }
                    }
                    ul { li { "Caller asset" } }
                    section { "aria-label": "Caller tool output",
                        button { r#type: "button", "Inspect tool result" }
                    }
                    if is_last_raw {
                        div { "Last raw child" }
                    } else {
                        ChatMessageBubble {
                            metadata: rsx! { "Bubble metadata" }, "Last bubble"
                        }
                    }
                }
            });
            let name = if is_first_raw {
                "Wrapper name"
            } else {
                "Bubble name"
            };
            let first = if is_first_raw {
                "Caller image"
            } else {
                "First bubble"
            };
            let last = if is_last_raw {
                "Last raw child"
            } else {
                "Last bubble"
            };
            let metadata = if is_last_raw {
                "Wrapper metadata"
            } else {
                "Bubble metadata"
            };
            let position = |text| {
                html.find(text)
                    .unwrap_or_else(|| panic!("missing {text}: {html}"))
            };
            assert!(position("Caller avatar") < position(name), "{html}");
            assert!(position(name) < position(first), "{html}");
            assert!(position(first) < position("Caller asset"), "{html}");
            assert!(
                position("Caller asset") < position("Inspect tool result"),
                "{html}"
            );
            assert!(position("Inspect tool result") < position(last), "{html}");
            assert!(position(last) < position(metadata), "{html}");
            assert_eq!(
                html.contains("astryx-chat-message__name"),
                is_first_raw,
                "{html}"
            );
            assert_eq!(
                html.contains("astryx-chat-message-bubble__name"),
                !is_first_raw,
                "{html}"
            );
            assert_eq!(html.contains("aria-labelledby="), is_first_raw, "{html}");
            assert_eq!(
                html.contains("astryx-chat-message__metadata"),
                is_last_raw,
                "{html}"
            );
            assert_eq!(
                html.contains("astryx-chat-message-bubble__metadata"),
                !is_last_raw,
                "{html}"
            );
            assert_eq!(html.contains("<img"), is_first_raw, "{html}");
            assert!(html.contains("<ul") && html.contains("<li"), "{html}");
            assert!(
                html.contains("<button") && html.contains("type=\"button\""),
                "{html}"
            );
        }
    }
}
