use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageList, ChatMessageListAlign,
    ChatMessageSender, ChatSystemMessage, SpacingStep,
};

#[test]
fn log_owns_semantics_and_reflects_streaming() {
    let html = render_element(rsx! {
        ChatMessageList { id: "transcript", "aria-label": "Conversation", role: "region", tabindex: "-1",
            is_streaming: true, density: ChatDensity::Compact, gap: SpacingStep::Zero, align: ChatMessageListAlign::Top,
            "Message"
        }
    });
    for expected in [
        "id=\"transcript\"",
        "aria-label=\"Conversation\"",
        "role=\"log\"",
        "tabindex=\"0\"",
        "aria-live=\"polite\"",
        "aria-busy=\"true\"",
        "--_chat-list-gap:var(--spacing-0)",
        "data-density=\"compact\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("region") && !html.contains("__spacer"),
        "{html}"
    );
}

#[test]
fn empty_state_only_replaces_top_level_empty_children() {
    let html = render_element(rsx! { ChatMessageList { empty_state: rsx! { "0" } } });
    assert!(
        html.contains(">0</div>") && html.contains("__spacer") && !html.contains("aria-busy"),
        "{html}"
    );
    let html =
        render_element(rsx! { ChatMessageList { empty_state: rsx! { "Empty" }, "Message" } });
    assert!(
        html.contains("Message") && !html.contains("Empty"),
        "{html}"
    );

    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" },
            if false { "Hidden message" }
        }
    });
    assert!(html.contains("No messages"), "{html}");

    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" },
            for _ in 0..0 { "Hidden message" }
        }
    });
    assert!(html.contains("No messages"), "{html}");
}

#[test]
fn a_placeholder_does_not_hide_other_children() {
    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" },
            if false { "Hidden message" }
            if true { "Visible message" }
        }
    });
    assert!(html.contains("Visible message"), "{html}");
    assert!(!html.contains("No messages"), "{html}");
}

#[component]
fn EmptyMessage() -> Element {
    VNode::empty()
}

#[test]
fn a_message_component_counts_as_content_even_if_it_renders_nothing() {
    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" }, EmptyMessage {} }
    });
    assert!(!html.contains("No messages"), "{html}");
}

#[test]
fn every_supported_gap_overrides_the_density_default() {
    for (gap, suffix) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0-5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1-5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        for (density, name) in [
            (ChatDensity::Compact, "compact"),
            (ChatDensity::Balanced, "balanced"),
            (ChatDensity::Spacious, "spacious"),
        ] {
            let html = render_element(rsx! { ChatMessageList { density, gap, "Message" } });
            assert!(html.contains(&format!("data-density=\"{name}\"")), "{html}");
            assert!(
                html.contains(&format!("--_chat-list-gap:var(--spacing-{suffix})")),
                "{html}"
            );
        }
    }
    let html = render_element(rsx! { ChatMessageList { "Message" } });
    assert!(!html.contains("--_chat-list-gap"), "{html}");
}

#[test]
fn list_density_variants_leave_omitted_gap_to_the_stylesheet() {
    for (density, name) in [
        (ChatDensity::Compact, "compact"),
        (ChatDensity::Balanced, "balanced"),
        (ChatDensity::Spacious, "spacious"),
    ] {
        let html = render_element(rsx! { ChatMessageList { density, "Message" } });
        assert!(html.contains(&format!("data-density=\"{name}\"")), "{html}");
        assert!(!html.contains("--_chat-list-gap"), "{html}");
    }
    let html = render_element(rsx! { ChatMessageList { "Message" } });
    assert!(html.contains("data-density=\"balanced\""), "{html}");
}

#[test]
fn bottom_is_default_and_only_top_omits_the_decorative_spacer() {
    let default_html = render_element(rsx! { ChatMessageList { "Message" } });
    let bottom_html = render_element(rsx! {
        ChatMessageList { align: ChatMessageListAlign::Bottom, "Message" }
    });
    let top_html = render_element(rsx! {
        ChatMessageList { align: ChatMessageListAlign::Top, "Message" }
    });
    assert_eq!(default_html, bottom_html);
    assert!(
        bottom_html.contains("__spacer\" aria-hidden=\"true\""),
        "{bottom_html}"
    );
    assert!(!top_html.contains("__spacer"), "{top_html}");
    assert!(top_html.contains("Message"), "{top_html}");
}

#[test]
fn message_and_system_message_children_preserve_order_over_empty_state() {
    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" },
            ChatSystemMessage { "History begins" }
            ChatMessage { sender: ChatMessageSender::User, "Question" }
            ChatMessage { sender: ChatMessageSender::Assistant, "Answer" }
        }
    });
    assert!(!html.contains("No messages"), "{html}");
    assert!(html.contains("astryx-chat-system-message"), "{html}");
    assert_eq!(html.matches("<article ").count(), 2, "{html}");
    let system = html.find("History begins").unwrap();
    let question = html.find("Question").unwrap();
    let answer = html.find("Answer").unwrap();
    assert!(system < question && question < answer, "{html}");
}

#[test]
fn streaming_defaults_to_false_and_owned_live_attributes_cannot_be_overridden() {
    let default_html = render_element(rsx! { ChatMessageList { "Completed response" } });
    let false_html = render_element(rsx! {
        ChatMessageList { is_streaming: false, "Completed response" }
    });
    assert_eq!(default_html, false_html);
    for is_streaming in [false, true] {
        let html = render_element(rsx! {
            ChatMessageList {
                is_streaming,
                role: "alert",
                "aria-live": "assertive",
                "aria-busy": "false",
                tabindex: "-1",
                "Completed response"
            }
        });
        assert_eq!(html.matches("role=\"log\"").count(), 1, "{html}");
        assert_eq!(html.matches("aria-live=\"polite\"").count(), 1, "{html}");
        assert!(html.contains("tabindex=\"0\""), "{html}");
        assert_eq!(html.contains("aria-busy=\"true\""), is_streaming, "{html}");
        assert!(!html.contains("aria-busy=\"false\""), "{html}");
        assert!(
            !html.contains("assertive") && !html.contains("role=\"alert\""),
            "{html}"
        );
    }
}

fn assert_node_density(html: &str, id: &str, density: &str) {
    assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1, "{html}");
    let before_id = html.split(&format!("id=\"{id}\"")).next().unwrap();
    let tag_start = before_id.rfind('<').unwrap();
    let tag = html[tag_start..].split('>').next().unwrap();
    assert!(
        tag.contains(&format!("data-density=\"{density}\"")),
        "{id}: {tag}"
    );
}

#[test]
fn omitted_and_all_explicit_densities_override_each_list_independently() {
    for (parent_density, parent_name) in [
        (ChatDensity::Compact, "compact"),
        (ChatDensity::Balanced, "balanced"),
        (ChatDensity::Spacious, "spacious"),
    ] {
        for sender in [
            ChatMessageSender::Assistant,
            ChatMessageSender::User,
            ChatMessageSender::System,
        ] {
            for (density, name) in [
                (None, parent_name),
                (Some(ChatDensity::Compact), "compact"),
                (Some(ChatDensity::Balanced), "balanced"),
                (Some(ChatDensity::Spacious), "spacious"),
            ] {
                let html = render_element(rsx! {
                    ChatMessageList { id: "parent", density: parent_density,
                        ChatMessage { id: "message", sender, density,
                            ChatMessageBubble { id: "bubble", "Body" }
                        }
                    }
                });
                assert_node_density(&html, "parent", parent_name);
                assert_node_density(&html, "message", name);
                assert_node_density(&html, "bubble", name);
            }
        }
    }
}

#[test]
fn nearest_list_wins_and_omitted_nested_list_density_defaults_to_balanced() {
    for outer_density in [
        ChatDensity::Compact,
        ChatDensity::Balanced,
        ChatDensity::Spacious,
    ] {
        for (inner_density, name) in [
            (None, "balanced"),
            (Some(ChatDensity::Compact), "compact"),
            (Some(ChatDensity::Balanced), "balanced"),
            (Some(ChatDensity::Spacious), "spacious"),
        ] {
            let inner = match inner_density {
                Some(density) => rsx! {
                    ChatMessageList { id: "inner", density,
                        ChatMessage { id: "message", sender: ChatMessageSender::Assistant,
                            ChatMessageBubble { id: "bubble", "Nearest list" }
                        }
                    }
                },
                None => rsx! {
                    ChatMessageList { id: "inner",
                        ChatMessage { id: "message", sender: ChatMessageSender::Assistant,
                            ChatMessageBubble { id: "bubble", "Nearest list" }
                        }
                    }
                },
            };
            let html = render_element(rsx! {
                ChatMessageList { density: outer_density, {inner} }
            });
            assert_node_density(&html, "inner", name);
            assert_node_density(&html, "message", name);
            assert_node_density(&html, "bubble", name);
        }
    }
}

#[component]
fn TranscriptWithHistory() -> Element {
    let action = use_callback(|()| -> Pin<Box<dyn Future<Output = ()>>> {
        panic!("SSR must not load older messages");
    });
    rsx! { ChatMessageList { scroll_to_top_action: action, "Latest reply" } }
}

#[test]
fn configured_history_renders_a_silent_sentinel_but_is_not_initially_pending() {
    let html = render_element(rsx! { TranscriptWithHistory {} });
    let sentinel = html
        .split("astryx-chat-message-list__sentinel")
        .nth(1)
        .unwrap();
    assert!(
        sentinel
            .split('>')
            .next()
            .unwrap()
            .contains("aria-hidden=\"true\"")
    );
    assert!(sentinel.contains("Latest reply"));
    assert!(
        !html.contains("astryx-chat-message-list__loading"),
        "{html}"
    );
    let html = render_element(rsx! { ChatMessageList { "Latest reply" } });
    assert!(
        !html.contains("astryx-chat-message-list__sentinel"),
        "{html}"
    );
}
