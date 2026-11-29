use dioxus::prelude::*;

use astryx_dioxus::{
    BadgeVariant, Button, ChatComposer, ChatComposerToken, ChatDensity, ChatLayout, ChatMessage,
    ChatMessageBubble, ChatMessageBubbleVariant, ChatMessageList, ChatMessageSender,
    ChatSystemMessage, ChatSystemMessageVariant, ChatTokenizedText, Markdown, MarkdownDensity,
};

#[component]
fn GrowingTranscript() -> Element {
    let mut count = use_signal(|| 12);
    rsx! {
        div { style: "height:360px;display:flex;border:1px solid var(--color-border)",
            ChatLayout { id: "chat-layout-main",
                composer: rsx! {
                    div { style: "display:flex;gap:8px;align-items:center;background:var(--color-background-surface)",
                        input { "aria-label": "Message draft", placeholder: "Write a message" }
                        Button { label: "Add demo reply", onclick: move |_| count += 1 }
                    }
                },
                ChatMessageList {
                    for index in 1..=count() {
                        ChatMessage { key: "{index}", sender: if index % 2 == 0 { ChatMessageSender::User } else { ChatMessageSender::Assistant },
                            ChatMessageBubble { "Demo message {index}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PanelChat() -> Element {
    rsx! {
        div { style: "display:flex;width:450px;max-width:100%;height:600px;border-radius:8px;overflow:hidden;border:1px solid var(--color-border)",
            ChatLayout { id: "chat-layout-panel", density: ChatDensity::Compact,
                composer: rsx! { ChatComposer { on_submit: |_| {}, placeholder: "Ask something..." } },
                ChatMessageList { density: ChatDensity::Compact,
                    ChatSystemMessage { variant: ChatSystemMessageVariant::Divider, "Today" }
                    ChatMessage { sender: ChatMessageSender::User, density: ChatDensity::Compact,
                        ChatMessageBubble { "Can you review the Button component and fix the focus ring?" }
                    }
                    ChatMessage { sender: ChatMessageSender::Assistant, density: ChatDensity::Compact,
                        Markdown { density: MarkdownDensity::Compact,
                            source: "I'll check the Button component now.\n\nFound the issue — the border radius was hardcoded. Replaced with the theme token.",
                        }
                    }
                    ChatMessage { sender: ChatMessageSender::User, density: ChatDensity::Compact,
                        ChatMessageBubble { "Nice, can you also check the Card component?" }
                    }
                    ChatMessage { sender: ChatMessageSender::Assistant, density: ChatDensity::Compact,
                        Markdown { density: MarkdownDensity::Compact,
                            source: "Checking the component now.\n\nFound the issue — the border radius was hardcoded. Replaced with the theme token.",
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LayoutShowcase() -> Element {
    rsx! {
        div { style: "display:flex;flex-direction:column;width:450px;max-width:100%;height:100dvh",
            ChatLayout {
                composer: rsx! { ChatComposer { on_submit: |_| {}, placeholder: "Ask something..." } },
                ChatMessageList {
                    ChatMessage { sender: ChatMessageSender::User,
                        ChatMessageBubble {
                            ChatTokenizedText {
                                tokens: vec![ChatComposerToken::Badge {
                                    value: "/review".into(), label: "/review".into(),
                                    variant: BadgeVariant::BLUE, icon: None,
                                }],
                                text: "/review the changes in this file",
                            }
                        }
                    }
                    ChatMessage { sender: ChatMessageSender::Assistant,
                        ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost, "Reading the file now..." }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn ChatLayoutExamples() -> Element {
    rsx! {
        section { id: "chat-layout-examples",
            h2 { "ChatLayout" }
            h3 { "Growing transcript" }
            GrowingTranscript {}
            h3 { "ChatLayout — Panel View" }
            PanelChat {}
            h3 { "Chat Layout" }
            LayoutShowcase {}
        }
    }
}
