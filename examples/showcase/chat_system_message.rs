use dioxus::prelude::*;

use astryx_dioxus::{
    ChatMessageList, ChatSystemMessage, ChatSystemMessageVariant, Icon, SpacingStep, Text,
    TextColor, TextType, VStack,
};

#[component]
fn DateMarker(children: Element) -> Element {
    rsx! { ChatSystemMessage { variant: ChatSystemMessageVariant::Divider, {children} } }
}

#[component]
fn Notice(glyph: &'static str, children: Element) -> Element {
    rsx! {
        ChatSystemMessage {
            icon: rsx! { Icon { icon: rsx! {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                    "aria-hidden": "true", path { stroke_linecap: "round", stroke_linejoin: "round", d: glyph }
                }
            } } },
            {children}
        }
    }
}

// Heroicons v2.2.0, 24px outline (MIT); see THIRD_PARTY_NOTICES.md.
const JOIN: &str = "M18 7.5v3m0 0v3m0-3h3m-3 0h-3m-2.25-4.125a3.375 3.375 0 1 1-6.75 0 3.375 3.375 0 0 1 6.75 0ZM3 19.235v-.11a6.375 6.375 0 0 1 12.75 0v.109A12.318 12.318 0 0 1 9.374 21c-2.331 0-4.512-.645-6.374-1.766Z";
const LEAVE: &str = "M22 10.5h-6m-2.25-4.125a3.375 3.375 0 1 1-6.75 0 3.375 3.375 0 0 1 6.75 0ZM4 19.235v-.11a6.375 6.375 0 0 1 12.75 0v.109A12.318 12.318 0 0 1 10.374 21c-2.331 0-4.512-.645-6.374-1.766Z";
const LOCK: &str = "M16.5 10.5V6.75a4.5 4.5 0 1 0-9 0v3.75m-.75 11.25h10.5a2.25 2.25 0 0 0 2.25-2.25v-6.75a2.25 2.25 0 0 0-2.25-2.25H6.75a2.25 2.25 0 0 0-2.25 2.25v6.75a2.25 2.25 0 0 0 2.25 2.25Z";
const SPARK: &str = "M9.813 15.904 9 18.75l-.813-2.846a4.5 4.5 0 0 0-3.09-3.09L2.25 12l2.846-.813a4.5 4.5 0 0 0 3.09-3.09L9 5.25l.813 2.846a4.5 4.5 0 0 0 3.09 3.09L15.75 12l-2.846.813a4.5 4.5 0 0 0-3.09 3.09ZM18.259 8.715 18 9.75l-.259-1.035a3.375 3.375 0 0 0-2.455-2.456L14.25 6l1.036-.259a3.375 3.375 0 0 0 2.455-2.456L18 2.25l.259 1.035a3.375 3.375 0 0 0 2.456 2.456L21.75 6l-1.035.259a3.375 3.375 0 0 0-2.456 2.456ZM16.894 20.567 16.5 21.75l-.394-1.183a2.25 2.25 0 0 0-1.423-1.423L13.5 18.75l1.183-.394a2.25 2.25 0 0 0 1.423-1.423l.394-1.183.394 1.183a2.25 2.25 0 0 0 1.423 1.423L19.5 18.75l-1.183.394a2.25 2.25 0 0 0-1.423 1.423Z";
const SHIELD: &str = "M9 12.75 11.25 15 15 9.75m-3-7.036A11.959 11.959 0 0 1 3.598 6 11.99 11.99 0 0 0 3 9.749c0 5.592 3.824 10.29 9 11.623 5.176-1.332 9-6.03 9-11.622 0-1.31-.21-2.571-.598-3.751h-.152c-3.196 0-6.1-1.248-8.25-3.285Z";
const CHECK: &str = "M9 12.75 11.25 15 15 9.75M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z";

#[component]
pub(super) fn ChatSystemMessageExamples() -> Element {
    rsx! {
        section { id: "chat-system-message-examples",
            h2 { "ChatSystemMessage" }
            div { style: "max-width:480px",
                h3 { id: "system-showcase-title", "Chat System Message" }
                ChatMessageList { "aria-labelledby": "system-showcase-title",
                    DateMarker { "March 15, 2026" }
                    ChatSystemMessage { "Alex joined the conversation" }
                    ChatSystemMessage { "Agent is thinking…" }
                    DateMarker { "Today" }
                    ChatSystemMessage { "Conversation marked as resolved" }
                }
                h3 { "ChatSystemMessage — Variants" }
                VStack { gap: SpacingStep::Four,
                    VStack { gap: SpacingStep::One,
                        Text { id: "system-default-title", text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Default" }
                        ChatMessageList { "aria-labelledby": "system-default-title",
                            ChatSystemMessage { "Alex joined the conversation" }
                            ChatSystemMessage { "Conversation marked as resolved" }
                        }
                    }
                    VStack { gap: SpacingStep::One,
                        Text { id: "system-divider-title", text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Divider" }
                        ChatMessageList { "aria-labelledby": "system-divider-title",
                            DateMarker { "March 15, 2026" }
                            DateMarker { "Today" }
                        }
                    }
                }
                h3 { id: "system-icon-title", "ChatSystemMessage — Icon" }
                VStack { gap: SpacingStep::Four,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Icons reinforce the message type" }
                    ChatMessageList { "aria-labelledby": "system-icon-title",
                        Notice { glyph: JOIN, "Jordan was added to the conversation" }
                        Notice { glyph: LOCK, "Messages are end-to-end encrypted" }
                        Notice { glyph: SPARK, "Agent is generating a response…" }
                        Notice { glyph: SHIELD, "Conversation verified by admin" }
                    }
                }
                h3 { id: "system-status-title", "ChatSystemMessage — Status Updates" }
                ChatMessageList { "aria-labelledby": "system-status-title",
                    DateMarker { "March 14, 2026" }
                    Notice { glyph: JOIN, "Sarah Chen joined the conversation" }
                    ChatSystemMessage { "Topic changed to \"Q2 Launch Planning\"" }
                    DateMarker { "March 15, 2026" }
                    Notice { glyph: LEAVE, "Alex Rivera left the conversation" }
                    DateMarker { "Today" }
                    Notice { glyph: CHECK, "Conversation marked as resolved" }
                }
            }
        }
    }
}
