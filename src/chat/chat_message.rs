use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::chat_context::ChatListContext;
use super::chat_message_context::ChatMessageContext;
use crate::i18n::use_message;
use crate::utils::is_renderable::is_renderable;

/// Sender determines message alignment and the default accessible name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChatMessageSender {
    Assistant,
    User,
    System,
}

/// Spacing between the avatar and body and between body children.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ChatDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

/// An article that groups one sender's message content and metadata.
#[component]
pub fn ChatMessage(
    sender: ChatMessageSender,
    /// Raw content sits flush with the message edge; use a ghost bubble to align it to bubble text.
    children: Element,
    #[props(default)] avatar: Option<Element>,
    /// Use for a raw first child. If the first child is a bubble, put the name on that bubble.
    #[props(default)]
    name: Option<Element>,
    /// Use for a raw last child. If the last child is a bubble, put metadata on that bubble.
    #[props(default)]
    metadata: Option<Element>,
    /// Omit to inherit the nearest list density, or Balanced outside a list.
    /// Every explicit value, including Balanced, overrides the list. Direct
    /// `ChatMessageProps` construction uses `None` or `Some(ChatDensity::…)`;
    /// ordinary RSX also accepts `density: ChatDensity::…`.
    #[props(default)]
    density: Option<ChatDensity>,
    /// Localized accessible fallback when no visible sender name is available.
    #[props(default)]
    label: Option<String>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let list_context = try_consume_context::<ChatListContext>();
    let density = density
        .unwrap_or_else(|| list_context.map_or(ChatDensity::Balanced, |context| (context.0)()));
    let mut context = use_context_provider(|| ChatMessageContext(Signal::new((sender, density))));
    if *context.0.peek() != (sender, density) {
        context.0.set((sender, density));
    }
    let name_id = use_hook(|| format!("astryx-chat-message-name-{}", current_scope_id().0));
    let sender_name = match sender {
        ChatMessageSender::Assistant => "assistant",
        ChatMessageSender::User => "user",
        ChatMessageSender::System => "system",
    };
    let fallback_label = label.unwrap_or_else(|| {
        use_message("@astryx.chatMessage.messageFrom", "Message from {sender}")
            .replace("{sender}", sender_name)
    });
    let density_name = match density {
        ChatDensity::Compact => "compact",
        ChatDensity::Balanced => "balanced",
        ChatDensity::Spacious => "spacious",
    };
    let has_slots = sender != ChatMessageSender::System;
    let avatar = avatar.filter(|slot| has_slots && is_renderable(slot));
    let name = name.filter(|slot| has_slots && is_renderable(slot));
    let labelled_by = name.as_ref().map(|_| name_id.clone());
    let metadata = metadata.filter(|slot| has_slots && is_renderable(slot));
    let attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "class"
                    | "style"
                    | "data-sender"
                    | "data-density"
                    | "aria-label"
                    | "aria-labelledby"
            )
        })
        .collect::<Vec<_>>();
    rsx! {
        article { class: "astryx-chat-message {class}", style,
            "data-sender": sender_name, "data-density": density_name,
            "aria-label": fallback_label,
            "aria-labelledby": labelled_by,
            ..attributes,
            if let Some(avatar) = avatar { div { class: "astryx-chat-message__avatar", {avatar} } }
            div { class: "astryx-chat-message__column",
                if let Some(name) = name { div { id: name_id, class: "astryx-chat-message__name", {name} } }
                div { class: "astryx-chat-message__body", {children} }
                if let Some(metadata) = metadata { div { class: "astryx-chat-message__metadata", {metadata} } }
            }
        }
    }
}
