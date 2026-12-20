use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageMetadata, ChatMessageProps,
    ChatMessageSender, InternationalizationProvider, MessagesByLocale,
};

#[test]
fn omission_and_explicit_variants_resolve_identically_on_standalone_article_and_bubble() {
    for (density, name) in [
        (None, "balanced"),
        (Some(ChatDensity::Compact), "compact"),
        (Some(ChatDensity::Balanced), "balanced"),
        (Some(ChatDensity::Spacious), "spacious"),
    ] {
        let html = render_element(rsx! {
            ChatMessage { sender: ChatMessageSender::Assistant, density,
                ChatMessageBubble { name: rsx! { "Agent" }, metadata: rsx! { "Sent" }, "Body" }
            }
        });
        // Article, bubble, and the bubble's two sibling slots share one resolution.
        assert_eq!(
            html.matches(&format!("data-density=\"{name}\"")).count(),
            4,
            "{html}"
        );
        assert_eq!(html.matches("data-density=").count(), 4, "{html}");
    }
}

#[test]
fn public_props_retain_omission_and_typed_rsx_adapter_distinguishes_balanced() {
    let mut props = ChatMessageProps::builder()
        .sender(ChatMessageSender::Assistant)
        .children(rsx! { "Body" })
        .build();
    assert!(props.density.is_none());
    // Direct public-props construction/assignment now explicitly represents omission.
    props.density = Some(ChatDensity::Balanced);
    assert!(props.density == Some(ChatDensity::Balanced));
    props.density = None;
    assert!(props.density.is_none());

    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant, density: ChatDensity::Balanced, "Body" }
    });
    assert!(html.contains("data-density=\"balanced\""), "{html}");
}

#[test]
fn user_article_owns_name_density_and_metadata_direction() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatMessage { sender: ChatMessageSender::User, density: ChatDensity::Compact,
                name: rsx! { "Alex" }, "aria-label": "Not the sender", id: "message",
                metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { "2:30 PM" } } },
                "Body"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "<article",
        "id=\"message\"",
        "data-sender=\"user\"",
        "data-density=\"compact\"",
        "aria-label=\"Message from user\"",
        "aria-labelledby=\"astryx-chat-message-name-",
        "data-user=\"true\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("Not the sender"));
}

#[test]
fn system_article_omits_identity_and_metadata_slots() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatMessage { sender: ChatMessageSender::System, name: rsx! { "Ignored name" },
                avatar: rsx! { "Ignored avatar" }, metadata: rsx! { "Ignored metadata" },
                "System message"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("System message")
            && html.contains("data-sender=\"system\"")
            && html.contains("aria-label=\"Message from system\""),
        "{html}"
    );
    assert!(
        !html.contains("Ignored") && !html.contains("aria-labelledby"),
        "{html}"
    );
}

#[test]
fn absent_and_empty_slots_use_the_catalog_fallback() {
    let messages = MessagesByLocale::from([(
        "fr".into(),
        [(
            "@astryx.chatMessage.messageFrom".into(),
            "Message de : {sender}".into(),
        )]
        .into(),
    )]);
    let html = render_element(rsx! {
        InternationalizationProvider { locale: "fr-CA", messages,
            ChatMessage { sender: ChatMessageSender::Assistant,
                avatar: rsx! { if false { span {} } }, name: rsx! { "" },
                span { "Résumé" }
            }
        }
    });
    assert!(html.contains("data-density=\"balanced\""), "{html}");
    assert!(
        html.contains("aria-label=\"Message de : assistant\""),
        "{html}"
    );
    for absent in ["__avatar", "__name", "__metadata", "aria-labelledby"] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn wrapper_and_bubble_slots_can_be_owned_independently() {
    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::Assistant, density: ChatDensity::Spacious,
            name: rsx! { "Wrapper name" },
            img { src: "/attachment.png", alt: "Caller attachment" }
            ChatMessageBubble { metadata: rsx! { "Bubble metadata" }, "Closing bubble" }
        }
    });
    let name = html.find("Wrapper name").unwrap();
    let attachment = html.find("alt=\"Caller attachment\"").unwrap();
    let bubble = html.find("Closing bubble").unwrap();
    let metadata = html.find("Bubble metadata").unwrap();
    assert!(
        name < attachment && attachment < bubble && bubble < metadata,
        "{html}"
    );
    assert!(html.contains("astryx-chat-message__name"), "{html}");
    assert!(
        html.contains("astryx-chat-message-bubble__metadata"),
        "{html}"
    );
    assert!(!html.contains("astryx-chat-message__metadata"), "{html}");
    assert_eq!(
        html.matches("data-density=\"spacious\"").count(),
        3,
        "{html}"
    );
}
