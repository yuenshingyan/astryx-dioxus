use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageBubbleGroup, ChatMessageBubbleVariant,
    ChatMessageSender,
};

#[test]
fn every_sender_density_variant_and_group_reaches_the_bubble_surface() {
    for (sender, sender_name) in [
        (ChatMessageSender::User, "user"),
        (ChatMessageSender::Assistant, "assistant"),
        (ChatMessageSender::System, "system"),
    ] {
        for (density, density_name) in [
            (ChatDensity::Compact, "compact"),
            (ChatDensity::Balanced, "balanced"),
            (ChatDensity::Spacious, "spacious"),
        ] {
            for (variant, variant_name) in [
                (ChatMessageBubbleVariant::Filled, "filled"),
                (ChatMessageBubbleVariant::Ghost, "ghost"),
            ] {
                for (group, group_name) in [
                    (None, None),
                    (Some(ChatMessageBubbleGroup::First), Some("first")),
                    (Some(ChatMessageBubbleGroup::Middle), Some("middle")),
                    (Some(ChatMessageBubbleGroup::Last), Some("last")),
                ] {
                    let html = render_element(rsx! {
                        ChatMessage { sender, density,
                            ChatMessageBubble { variant, group, "Body" }
                        }
                    });
                    let (_, surface) = html
                        .split_once("class=\"astryx-chat-message-bubble")
                        .unwrap();
                    let (attributes, _) = surface.split_once('>').unwrap();
                    for expected in [
                        format!("data-sender=\"{sender_name}\""),
                        format!("data-density=\"{density_name}\""),
                        format!("data-variant=\"{variant_name}\""),
                    ] {
                        assert!(attributes.contains(&expected), "missing {expected}: {html}");
                    }
                    if let Some(group_name) = group_name {
                        assert!(
                            attributes.contains(&format!("data-group=\"{group_name}\"")),
                            "{html}"
                        );
                    } else {
                        assert!(!attributes.contains("data-group="), "{html}");
                    }
                    assert_eq!(html.matches("astryx-chat-message-bubble ").count(), 1);
                }
            }
        }
    }
}

#[test]
fn first_name_and_last_metadata_surround_arbitrary_grouped_children() {
    let html = render_element(rsx! {
        ChatMessage { sender: ChatMessageSender::User, density: ChatDensity::Spacious,
            ChatMessageBubble { group: ChatMessageBubbleGroup::First,
                name: rsx! { span { "Author" } },
                p { "Text with " strong { "Markdown-like markup" } }
            }
            ChatMessageBubble { group: ChatMessageBubbleGroup::Middle,
                button { r#type: "button", "Inspect attachment" }
            }
            ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                metadata: rsx! { time { datetime: "2026-04-10T09:15:00Z", "09:15" } },
                "Last body"
            }
        }
    });
    assert_eq!(html.matches("astryx-chat-message-bubble__name").count(), 1);
    assert_eq!(
        html.matches("astryx-chat-message-bubble__metadata").count(),
        1
    );
    for expected in [
        "<strong>Markdown-like markup</strong>",
        "type=\"button\"",
        "Inspect attachment</button>",
        "datetime=\"2026-04-10T09:15:00Z\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    let name = html.find("astryx-chat-message-bubble__name").unwrap();
    let first = html.find("data-group=\"first\"").unwrap();
    let middle = html.find("data-group=\"middle\"").unwrap();
    let last = html.find("data-group=\"last\"").unwrap();
    let metadata = html.find("astryx-chat-message-bubble__metadata").unwrap();
    assert!(name < first && first < middle && middle < last && last < metadata);
    assert!(html.contains("Last body</div><div"), "{html}");
}
