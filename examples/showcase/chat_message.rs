use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, ChatDensity, ChatMessage, ChatMessageBubble, ChatMessageBubbleGroup,
    ChatMessageBubbleVariant, ChatMessageList, ChatMessageMetadata, ChatMessageSender,
    ChatMessageStatus, InternationalizationProvider, MessagesByLocale, Text, TextColor, TextType,
    TextWeight,
};

fn agent_name() -> Element {
    rsx! {
        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
            weight: TextWeight::Semibold, "Agent"
        }
    }
}

#[component]
fn MessageDetails(
    clock: &'static str,
    caption: &'static str,
    #[props(default)] status: Option<ChatMessageStatus>,
    #[props(default)] has_model: bool,
) -> Element {
    rsx! {
        ChatMessageMetadata {
            timestamp: rsx! { time { datetime: "2026-04-28T{clock}", "{caption}" } },
            status,
            footer: has_model.then(|| rsx! {
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Claude Opus 4.6" }
            }),
        }
    }
}

#[component]
fn EmptyMessageSlot() -> Element {
    rsx! {}
}

#[component]
pub(super) fn ChatMessageExamples() -> Element {
    let mut is_user = use_signal(|| true);
    let messages = MessagesByLocale::from([(
        "fr".into(),
        [(
            "@astryx.chatMessage.messageFrom".into(),
            "Message de : {sender}".into(),
        )]
        .into(),
    )]);
    rsx! {
        section { id: "chat-message-examples",
            h2 { "ChatMessage" }
            h3 { "Showcase" }
            ChatMessageList { id: "chat-message-showcase", style: "max-width:600px",
                ChatMessage { sender: ChatMessageSender::User, id: "chat-message-user",
                    ChatMessageBubble { group: ChatMessageBubbleGroup::First,
                        "I just pushed the refactored auth module."
                    }
                    ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                        metadata: rsx! { MessageDetails { clock: "14:30:00", caption: "2:30 PM", status: ChatMessageStatus::Read } },
                        "Can you review the token validation changes?"
                    }
                }
                ChatMessage { sender: ChatMessageSender::Assistant, avatar: rsx! { Avatar { name: "Agent" } },
                    ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost, name: agent_name(),
                        metadata: rsx! { MessageDetails { clock: "14:31:00", caption: "2:31 PM", has_model: true } },
                        "Looks good — the refresh token rotation is solid and the error handling covers all the edge cases. Ship it."
                    }
                }
            }
            h3 { "ChatMessage — Avatar & Name" }
            ChatMessageList { id: "chat-message-avatar-name", style: "max-width:500px",
                ChatMessage { id: "chat-message-agent", sender: ChatMessageSender::Assistant,
                    density: ChatDensity::Spacious, avatar: rsx! { Avatar { name: "Agent" } },
                    ChatMessageBubble { name: agent_name(),
                        metadata: rsx! { MessageDetails { clock: "10:15:00", caption: "10:15 AM" } },
                        "I reviewed the pull request. The changes look solid — clean code and good test coverage."
                    }
                }
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble {
                        metadata: rsx! { MessageDetails { clock: "10:16:00", caption: "10:16 AM", status: ChatMessageStatus::Read } },
                        "Thanks! Merging it now."
                    }
                }
                ChatMessage { id: "chat-message-raw", sender: ChatMessageSender::Assistant, name: rsx! { "Agent" },
                    avatar: rsx! { Avatar { name: "Agent" } },
                    metadata: rsx! { MessageDetails { clock: "10:17:00", caption: "10:17 AM" } },
                    div { "I can run the deployment pipeline once it lands. Just let me know." }
                }
            }
            h3 { "ChatMessage — Ghost" }
            ChatMessageList { id: "chat-message-ghost", style: "max-width:500px",
                ChatMessage { sender: ChatMessageSender::Assistant,
                    ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost,
                        metadata: rsx! { MessageDetails { clock: "09:45:00", caption: "9:45 AM", has_model: true } },
                        div { "Here is an analysis of your production metrics from last week. Traffic peaked at 12,400 requests per second on Wednesday, with a p99 latency of 45ms. Error rate stayed below 0.1% across all endpoints." }
                    }
                }
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble { "That looks great. Can you compare it to the week before?" }
                }
                ChatMessage { sender: ChatMessageSender::Assistant,
                    ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost,
                        metadata: rsx! { MessageDetails { clock: "09:46:00", caption: "9:46 AM", has_model: true } },
                        "Compared to the previous week, traffic is up 8% and latency improved by 3ms. The deployment on Tuesday seems to have helped."
                    }
                }
            }
            h3 { "ChatMessage — Multi-Bubble" }
            ChatMessageList { id: "chat-message-multi-bubble", style: "max-width:500px",
                ChatMessage { sender: ChatMessageSender::User,
                    ChatMessageBubble { group: ChatMessageBubbleGroup::First,
                        "I have a couple of questions about the new API."
                    }
                    ChatMessageBubble { group: ChatMessageBubbleGroup::Middle,
                        "First, how should we handle pagination?"
                    }
                    ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                        metadata: rsx! { MessageDetails { clock: "11:00:00", caption: "11:00 AM", status: ChatMessageStatus::Delivered } },
                        "And second, what's the rate limit?"
                    }
                }
                ChatMessage { sender: ChatMessageSender::Assistant, avatar: rsx! { Avatar { name: "Agent" } },
                    ChatMessageBubble { group: ChatMessageBubbleGroup::First, name: agent_name(),
                        "Great questions! For pagination, use cursor-based with a limit parameter. The response includes a nextCursor field."
                    }
                    ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                        metadata: rsx! { MessageDetails { clock: "11:01:00", caption: "11:01 AM" } },
                        "Rate limit is 100 requests per minute per API key. You'll get a 429 response with a Retry-After header if you exceed it."
                    }
                }
            }
            h3 { "Sender context" }
            button { id: "chat-message-toggle", onclick: move |_| is_user.toggle(), "Switch sender" }
            ChatMessage { id: "chat-message-reactive", sender: if is_user() { ChatMessageSender::User } else { ChatMessageSender::Assistant },
                metadata: rsx! { ChatMessageMetadata { timestamp: rsx! { "2:30 PM" }, status: ChatMessageStatus::Sent } },
                "Sender preview"
            }
            ChatMessage { id: "chat-message-system", sender: ChatMessageSender::System,
                span { "End of transcript" }
            }
            h3 { "Empty slots" }
            InternationalizationProvider { locale: "fr", messages,
                ChatMessage { id: "chat-message-empty-slots", sender: ChatMessageSender::Assistant,
                    avatar: rsx! { EmptyMessageSlot {} }, name: rsx! { EmptyMessageSlot {} },
                    metadata: rsx! { EmptyMessageSlot {} },
                    span { "Résumé" }
                }
            }
        }
    }
}
