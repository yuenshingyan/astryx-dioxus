use dioxus::prelude::*;

use astryx_dioxus::{ChatLayoutScrollButton, SpacingStep, Text, TextColor, TextType, VStack};

#[component]
pub(super) fn ChatLayoutScrollButtonExamples() -> Element {
    let mut is_visible = use_signal(|| true);
    rsx! {
        section { id: "chat-layout-scroll-button-examples",
            h2 { "ChatLayoutScrollButton" }
            VStack { id: "chat-scroll-states", gap: SpacingStep::Four,
                VStack { gap: SpacingStep::One,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Hidden (user is at bottom)" }
                    ChatLayoutScrollButton { is_visible: false, onclick: |_| {} }
                }
                VStack { gap: SpacingStep::One,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Visible (user scrolled up)" }
                    ChatLayoutScrollButton { is_visible: true, onclick: |_| {} }
                }
                VStack { gap: SpacingStep::One,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Expanded with label (new messages arrived)" }
                    ChatLayoutScrollButton { is_visible: true, label: "New messages", onclick: |_| {} }
                }
            }
            h3 { "ChatLayoutScrollButton — Labels" }
            VStack { id: "chat-scroll-labels", gap: SpacingStep::Four,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Labels expand the button to give context" }
                VStack { gap: SpacingStep::Three,
                    ChatLayoutScrollButton { is_visible: true, onclick: |_| {} }
                    ChatLayoutScrollButton { is_visible: true, label: "New messages", onclick: |_| {} }
                    ChatLayoutScrollButton { is_visible: true, label: "3 unread replies", onclick: |_| {} }
                }
            }
            h3 { "Visibility control" }
            p { "This standalone example hides the action on activation; it does not control a transcript." }
            button { id: "chat-scroll-show", r#type: "button", onclick: move |_| is_visible.set(true), "Show action" }
            ChatLayoutScrollButton { id: "chat-scroll-probe", is_visible: is_visible(), onclick: move |_| is_visible.set(false) }
        }
    }
}
