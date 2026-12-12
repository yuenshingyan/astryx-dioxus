use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageSender};

#[component]
fn NonRenderingSlot() -> Element {
    rsx! {}
}

#[test]
fn skipped_auxiliary_values_omit_wrappers_and_keep_sender_fallback() {
    // Rust slots are Option<Element>; absent and empty conditional branches
    // represent React's null/boolean nodes, not the text "true" or "false".
    for slot in [
        None,
        Some(rsx! { "" }),
        Some(rsx! { if false { "Not rendered" } }),
        Some(rsx! { if true {} }),
    ] {
        let html = render_element(rsx! {
            ChatMessage { sender: ChatMessageSender::User,
                avatar: slot.clone(), name: slot.clone(), metadata: slot,
                "Body remains"
            }
        });
        for absent in [
            "__avatar",
            "__name",
            "__metadata",
            "aria-labelledby",
            "Not rendered",
        ] {
            assert!(!html.contains(absent), "unexpected {absent}: {html}");
        }
        assert!(html.contains("aria-label=\"Message from user\""), "{html}");
        assert!(html.contains("Body remains"), "{html}");
    }
}

#[test]
fn non_rendering_components_keep_slots_for_dom_collapse_and_fallback() {
    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant,
            avatar: rsx! { NonRenderingSlot {} },
            name: rsx! { NonRenderingSlot {} },
            metadata: rsx! { NonRenderingSlot {} },
            "Body remains"
        }
    });
    for present in [
        "astryx-chat-message__avatar",
        "astryx-chat-message__name",
        "astryx-chat-message__metadata",
        "aria-labelledby=",
        "aria-label=\"Message from assistant\"",
        "Body remains",
    ] {
        assert!(html.contains(present), "missing {present}: {html}");
    }
    // SSR cannot prove CSS collapse or the computed accessible name; the
    // chat_message browser suite checks the EmptyMessageSlot fixture for both.
}

#[test]
fn numeric_zero_is_visible_in_all_auxiliary_slots() {
    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant,
            avatar: rsx! { "{0}" }, name: rsx! { "{0}" }, metadata: rsx! { "{0}" },
            "Body remains"
        }
    });
    for slot in ["__avatar", "__name", "__metadata"] {
        assert!(html.contains(slot), "missing {slot}: {html}");
    }
    assert_eq!(html.matches(">0<").count(), 3, "{html}");
    assert!(html.contains("aria-labelledby="), "{html}");
}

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
