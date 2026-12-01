use dioxus::prelude::*;

use astryx_dioxus::{
    BadgeVariant, ChatComposerToken, ChatMessage, ChatMessageBubble, ChatMessageList,
    ChatMessageSender, ChatTokenizedText,
};

fn badge(value: &str, label: &str, variant: BadgeVariant) -> ChatComposerToken {
    ChatComposerToken::Badge {
        value: value.into(),
        label: label.into(),
        variant,
        icon: None,
    }
}

#[component]
fn TokenPreview(is_basic: bool) -> Element {
    let mut tokens = vec![badge("@cindy", "@Cindy", BadgeVariant::BLUE)];
    let text = if is_basic {
        tokens.push(badge("@alex", "@Alex", BadgeVariant::BLUE));
        "Assign @cindy and @alex as reviewers."
    } else {
        tokens.extend([
            badge("#bug", "#bug", BadgeVariant::RED),
            badge("#feat", "#feature", BadgeVariant::GREEN),
        ]);
        "@cindy filed #bug and #feat for the sprint"
    };
    rsx! {
        ChatMessageList {
            ChatMessage { sender: ChatMessageSender::System,
                // The bubble is a flex container; keep the tokenized span in inline flow.
                ChatMessageBubble { div { ChatTokenizedText { tokens, text } } }
            }
        }
    }
}

#[component]
pub(super) fn ChatTokenizedTextExamples() -> Element {
    rsx! {
        section { id: "chat-tokenized-text-examples",
            h2 { "Chat Tokenized Text" }
            div { style: "max-width:440px",
                h3 { "ChatTokenizedText" }
                TokenPreview { is_basic: false }
                h3 { "ChatTokenizedText — Basic" }
                TokenPreview { is_basic: true }
                h3 { "ChatTokenizedText — Colors" }
                TokenPreview { is_basic: false }
            }
        }
    }
}
