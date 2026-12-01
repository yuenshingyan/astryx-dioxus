use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageBubbleGroup,
    ChatMessageBubbleVariant, ChatMessageList, ChatMessageListAlign, ChatMessageMetadata,
    ChatMessageSender, ChatMessageStatus, ClickableCard, Text, TextColor, TextDisplay, TextType,
    TextWeight, TimestampFormat, TimestampWithOptions, ToastOptions, ToastViewport, use_toast,
};

#[component]
fn AgentName() -> Element {
    rsx! { Text { text_type: TextType::SUPPORTING, weight: TextWeight::Semibold, color: TextColor::SECONDARY, "Agent" } }
}

#[component]
fn BubbleTime(value: &'static str) -> Element {
    rsx! { TimestampWithOptions { value, format: TimestampFormat::Time } }
}

#[component]
fn CustomContent() -> Element {
    let show_toast = use_toast();
    rsx! {
        ChatMessageList { id: "chat-bubble-custom-content", align: ChatMessageListAlign::Top, style: "max-width:520px",
            ChatMessage { sender: ChatMessageSender::User,
                ChatMessageBubble { "Can you pull up the Q3 report?" }
            }
            ChatMessage { sender: ChatMessageSender::Assistant,
                ChatMessageBubble {
                    name: rsx! { Text { text_type: TextType::SUPPORTING, weight: TextWeight::Semibold, color: TextColor::SECONDARY, "Navi" } },
                    "Sure, here is the artifact from last quarter."
                }
                ChatMessageBubble { id: "chat-bubble-wide", variant: ChatMessageBubbleVariant::Ghost, width: Some("100%".into()),
                    metadata: rsx! {
                        ChatMessageMetadata {
                            timestamp: rsx! { BubbleTime { value: "2026-04-28T09:45:00" } },
                            footer: rsx! { Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Claude Opus 4.6" } },
                        }
                    },
                    ClickableCard { label: "Open Q3 performance report",
                        onclick: move |_| {
                            if let Some(show_toast) = &show_toast {
                                show_toast(ToastOptions::new(rsx! { "Demo: the Q3 performance report would open here" }));
                            }
                        },
                        Text { weight: TextWeight::Semibold, display: TextDisplay::Block, "Q3 Performance Report" }
                        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, display: TextDisplay::Block,
                            "12 pages · updated 2 days ago"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn ChatMessageBubbleExamples() -> Element {
    rsx! {
        section { id: "chat-message-bubble-examples",
            h2 { "ChatMessageBubble" }
            h3 { "Showcase" }
            ChatMessageList { id: "chat-bubble-showcase", align: ChatMessageListAlign::Top, style: "max-width:600px",
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble { group: ChatMessageBubbleGroup::First, "I just pushed the latest changes to the feature branch." }
                    ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                        metadata: rsx! {
                            ChatMessageMetadata { timestamp: rsx! { BubbleTime { value: "2026-04-10T09:15:00" } }, status: ChatMessageStatus::Read }
                        },
                        "Can you review when you get a chance?"
                    }
                }
                ChatMessage { sender: ChatMessageSender::Assistant,
                    ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost,
                        metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { BubbleTime { value: "2026-04-10T09:16:00" } } } },
                        "The changes look great. Ship it!"
                    }
                }
            }
            h3 { "Variants" }
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Filled — sender-colored background (default)" }
            ChatMessageList { id: "chat-bubble-variants-filled", align: ChatMessageListAlign::Top, style: "max-width:500px",
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble { "Can you summarize the latest deployment logs?" }
                }
                ChatMessage { sender: ChatMessageSender::Assistant,
                    ChatMessageBubble { "The last deploy completed at 2:41 PM with zero errors across all three regions." }
                }
            }
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Ghost — transparent background, keeps alignment padding" }
            ChatMessageList { id: "chat-bubble-variants-ghost", align: ChatMessageListAlign::Top, style: "max-width:500px",
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost, "Can you summarize the latest deployment logs?" }
                }
                ChatMessage { sender: ChatMessageSender::Assistant,
                    ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost, "The last deploy completed at 2:41 PM with zero errors across all three regions." }
                }
            }
            h3 { "Grouping" }
            ChatMessageList { id: "chat-bubble-grouping", align: ChatMessageListAlign::Top, style: "max-width:500px",
                ChatMessage { sender: ChatMessageSender::Assistant, id: "chat-bubble-group", avatar: rsx! { Avatar { name: "Agent" } },
                    ChatMessageBubble { name: rsx! { AgentName {} }, group: ChatMessageBubbleGroup::First, "I reviewed the three files you shared." }
                    ChatMessageBubble { id: "chat-bubble-middle", group: ChatMessageBubbleGroup::Middle, "The data model looks solid, but the API handler has a race condition on concurrent writes." }
                    ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                        metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { BubbleTime { value: "2026-04-10T10:45:00" } } } },
                        "I can draft a fix if you want."
                    }
                }
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble { group: ChatMessageBubbleGroup::First, "Yes please!" }
                    ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                        metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { BubbleTime { value: "2026-04-10T10:46:00" } }, status: ChatMessageStatus::Delivered } },
                        "Also add a test for the concurrent case."
                    }
                }
            }
            h3 { "Density" }
            for (density, label) in [(ChatDensity::Compact, "Compact"), (ChatDensity::Balanced, "Balanced"), (ChatDensity::Spacious, "Spacious")] {
                div { key: "{label}", style: "max-width:400px;margin-block-end:var(--spacing-5)",
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{label}" }
                    // Pass density to both: ChatMessageList does not yet provide it to ChatMessage.
                    ChatMessageList { class: "chat-bubble-density-example", density, align: ChatMessageListAlign::Top,
                        ChatMessage { sender: ChatMessageSender::Assistant, density,
                            ChatMessageBubble { group: ChatMessageBubbleGroup::First, "The build completed in 4.2 seconds." }
                            ChatMessageBubble { group: ChatMessageBubbleGroup::Last, "All tests passed." }
                        }
                        ChatMessage { sender: ChatMessageSender::User, density,
                            ChatMessageBubble { "Ship it to staging." }
                        }
                    }
                }
            }
            h3 { "Metadata" }
            ChatMessageList { id: "chat-bubble-metadata", align: ChatMessageListAlign::Top, style: "max-width:500px",
                ChatMessage { sender: ChatMessageSender::Assistant, avatar: rsx! { Avatar { name: "Agent" } },
                    ChatMessageBubble { name: rsx! { AgentName {} },
                        metadata: rsx! {
                            ChatMessageMetadata {
                                timestamp: rsx! { BubbleTime { value: "2026-04-10T09:15:00" } },
                                footer: rsx! { Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Claude Opus 4.6" } },
                            }
                        },
                        "Your deployment finished successfully. All 14 checks passed."
                    }
                }
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble {
                        metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { BubbleTime { value: "2026-04-10T09:16:00" } }, status: ChatMessageStatus::Read } },
                        "Great, can you send me the production URL?"
                    }
                }
            }
            h3 { "Narrow slot reflow" }
            div { id: "chat-bubble-narrow", style: "width:min(100%, 320px)",
                ChatMessage { sender: ChatMessageSender::Assistant,
                    ChatMessageBubble {
                        name: rsx! { "LongUnbrokenSenderNameThatNeedsToWrapInANarrowTranscript" },
                        metadata: rsx! { "LongUnbrokenReferenceThatNeedsToWrapInANarrowTranscript" },
                        "Short reply."
                    }
                }
            }
            h3 { "Custom Content" }
            ToastViewport { CustomContent {} }
        }
    }
}
