use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageBubbleGroup, ChatMessageBubbleVariant,
    ChatMessageSender,
};

#[test]
fn bubble_slots_are_siblings_and_surface_inherits_message_context() {
    let mut dom = VirtualDom::new(|| {
        let zero = 0;
        rsx! {
            ChatMessage { sender: ChatMessageSender::User, density: ChatDensity::Spacious,
                ChatMessageBubble { id: "surface", group: ChatMessageBubbleGroup::Last,
                    variant: ChatMessageBubbleVariant::Ghost, width: Some("100%".into()),
                    name: rsx! { "Author" }, metadata: rsx! { "{zero}" }, "Body"
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "data-chat-name=\"true\"",
        "data-sender=\"user\"",
        "data-density=\"spacious\"",
        "data-variant=\"ghost\"",
        "data-group=\"last\"",
        "width:100%;max-width:none;",
        "</div><div",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(html.find("Author").unwrap() < html.find("id=\"surface\"").unwrap());
    assert!(
        html.contains(">Body</div><div") && html.contains(">0</div>"),
        "{html}"
    );
}

#[test]
fn empty_slots_leave_only_the_standalone_surface() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatMessageBubble { name: rsx! {}, metadata: rsx! { "" }, {rsx! {}} }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("<div").count(), 1, "{html}");
    for expected in [
        "data-sender=\"assistant\"",
        "data-density=\"balanced\"",
        "data-variant=\"filled\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("data-group="), "{html}");
}

#[test]
fn system_bubble_inherits_compact_context_and_supports_numeric_width_and_custom_children() {
    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::System, density: ChatDensity::Compact,
            ChatMessageBubble { width: Some(420.into()),
                img { src: "/attachment.png", alt: "Deployment report" }
            }
        }
    });
    let (_, bubble) = html
        .split_once("class=\"astryx-chat-message-bubble")
        .unwrap();
    for expected in [
        "data-sender=\"system\"",
        "data-density=\"compact\"",
        "width:420px;max-width:none;",
        "alt=\"Deployment report\"",
    ] {
        assert!(bubble.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn raw_last_child_uses_message_metadata_after_the_bubble_body() {
    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant,
            metadata: rsx! { "Parent timestamp" },
            ChatMessageBubble {
                name: rsx! { "Agent" },
                metadata: rsx! { if false { "Not rendered" } },
                "Introduction"
            }
            p { "Raw last child" }
        }
    });
    assert!(html.contains("astryx-chat-message-bubble__name"), "{html}");
    assert!(
        !html.contains("astryx-chat-message-bubble__metadata"),
        "{html}"
    );
    assert!(html.contains("astryx-chat-message__metadata"), "{html}");
    assert!(
        html.find("Raw last child").unwrap() < html.find("Parent timestamp").unwrap(),
        "{html}"
    );
}
