use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, ChatDensity, ChatLayout, ChatMessage, ChatMessageBubble,
    ChatMessageBubbleGroup, ChatMessageBubbleVariant, ChatMessageList, ChatMessageListAlign,
    ChatMessageMetadata, ChatMessageSender, ChatMessageStatus, ChatSystemMessage,
    ChatSystemMessageVariant, CodeBlockProps, CodeBlockWithLanguage, Divider, HStack, Markdown,
    MarkdownDensity, SpacingStep, StackWrap, Text, TextColor, TextType, Theme, ThemeName,
    Timestamp, TimestampFormat, Token, VStack,
};

const REPORT_CODE: &str = "const [state, dispatch] = useReducer(\n  (state, action) => ({\n    ...state,\n    [action.field]: action.value,\n  }),\n  { name: '', email: '' }\n);";
const FIRST_MESSAGE_UNIX_SECONDS: i64 = 1_773_585_000;

fn message_time(offset_seconds: i64, status: Option<ChatMessageStatus>) -> Element {
    let value = FIRST_MESSAGE_UNIX_SECONDS + offset_seconds;
    rsx! { ChatMessageMetadata { timestamp: rsx! { Timestamp { value, format: TimestampFormat::Time } }, status } }
}

#[component]
fn DensityTranscript(density: ChatDensity, gap: Option<SpacingStep>) -> Element {
    let avatar_size = if density == ChatDensity::Compact {
        AvatarSize::Small
    } else {
        AvatarSize::Medium
    };
    rsx! {
        ChatMessageList { density, gap,
            ChatMessage { sender: ChatMessageSender::User,
                ChatMessageBubble { "How does density work?" }
            }
            ChatMessage { sender: ChatMessageSender::Assistant,
                avatar: rsx! { Avatar { name: "Agent", size: avatar_size } },
                ChatMessageBubble { "Density provides default spacing at every level — message gap, bubble padding, and gap between child elements. Use gap to tune row spacing independently." }
            }
        }
    }
}

// Stable, unchanged probe props ensure list updates reach memoized descendants
// through context, rather than through an explicit child-density workaround.
#[component]
fn DensityProbe(id: String, density: Option<ChatDensity>) -> Element {
    rsx! {
        ChatMessage { id: id.clone(), sender: ChatMessageSender::Assistant, density,
            ChatMessageBubble { id: "{id}-bubble",
                name: rsx! { "Agent" }, metadata: rsx! { "Density diagnostic" }, "Inherited or overridden density"
            }
        }
    }
}

fn next_density(density: ChatDensity) -> ChatDensity {
    match density {
        ChatDensity::Compact => ChatDensity::Balanced,
        ChatDensity::Balanced => ChatDensity::Spacious,
        ChatDensity::Spacious => ChatDensity::Compact,
    }
}

#[component]
fn DensityDiagnostics() -> Element {
    let mut outer = use_signal(|| ChatDensity::Compact);
    let mut inner = use_signal(|| ChatDensity::Spacious);
    let mut density_override = use_signal(|| None::<ChatDensity>);
    rsx! {
        div { id: "chat-list-density-diagnostics",
            h3 { "Density inheritance diagnostics (separate from the named example)" }
            button { id: "chat-density-cycle-outer", onclick: move |_| outer.set(next_density(outer())), "Cycle outer density" }
            button { id: "chat-density-cycle-inner", onclick: move |_| inner.set(next_density(inner())), "Cycle nearest density" }
            for (name, density) in [
                ("omitted", None),
                ("balanced", Some(ChatDensity::Balanced)),
                ("compact", Some(ChatDensity::Compact)),
                ("spacious", Some(ChatDensity::Spacious)),
            ] {
                button { id: "chat-density-override-{name}", onclick: move |_| density_override.set(density), "Override: {name}" }
            }
            DensityProbe { id: "chat-density-standalone" }
            ChatMessageList { id: "chat-density-outer", density: outer(),
                DensityProbe { id: "chat-density-inherited" }
                DensityProbe { id: "chat-density-explicit-balanced", density: ChatDensity::Balanced }
                DensityProbe { id: "chat-density-explicit-compact", density: ChatDensity::Compact }
                DensityProbe { id: "chat-density-explicit-spacious", density: ChatDensity::Spacious }
                DensityProbe { id: "chat-density-dynamic-override", density: density_override() }
                ChatMessageList { id: "chat-density-inner", density: inner(),
                    DensityProbe { id: "chat-density-nearest" }
                }
                ChatMessageList { id: "chat-density-inner-default",
                    DensityProbe { id: "chat-density-nearest-default" }
                }
                DensityProbe { id: "chat-density-after-nested" }
            }
        }
    }
}

#[component]
fn FullFeatured() -> Element {
    rsx! {
        ChatMessageList { id: "chat-list-full-featured",
            ChatSystemMessage { variant: ChatSystemMessageVariant::Divider, "Today" }
            ChatMessage { sender: ChatMessageSender::User,
                HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                    Token { label: "useReducer.ts" }
                    Token { label: "formState.ts" }
                }
                ChatMessageBubble { metadata: message_time(0, Some(ChatMessageStatus::Read)), "Can you review these files?" }
            }
            ChatMessage { sender: ChatMessageSender::Assistant, avatar: rsx! { Avatar { name: "Agent" } },
                ChatMessageBubble { group: ChatMessageBubbleGroup::First,
                    Markdown { density: MarkdownDensity::Compact, source: "Sure! Here's the key pattern from **useReducer.ts**:" }
                }
                ChatMessageBubble { group: ChatMessageBubbleGroup::Last,
                    Markdown { density: MarkdownDensity::Compact, source: "The reducer is **pure and easy to test** — pass in state and action, assert on the output." }
                }
                ChatMessageBubble { variant: ChatMessageBubbleVariant::Ghost, group: ChatMessageBubbleGroup::Middle,
                    metadata: message_time(30, None),
                    CodeBlockWithLanguage { language: "tsx", block: CodeBlockProps::builder().code(REPORT_CODE).build() }
                }
            }
            ChatSystemMessage { "Agent shared a code snippet" }
            ChatMessage { sender: ChatMessageSender::User,
                ChatMessageBubble { metadata: message_time(60, Some(ChatMessageStatus::Delivered)), "That's clean, thanks!" }
            }
        }
    }
}

#[component]
fn HistoryTranscript() -> Element {
    let mut is_enabled = use_signal(|| false);
    let mut align = use_signal(|| ChatMessageListAlign::Bottom);
    let mut oldest = use_signal(|| 5);
    let mut newest = use_signal(|| 12);
    let load_older = use_callback(move |()| -> Pin<Box<dyn Future<Output = ()>>> {
        Box::pin(async move {
            let _ = document::eval(
                "await new Promise(resolve => setTimeout(resolve, 2000)); return true;",
            )
            .await;
            oldest -= 1;
        })
    });
    rsx! {
        button { id: "chat-list-toggle-history", onclick: move |_| is_enabled.toggle(),
            "aria-pressed": is_enabled().to_string(), "Load history on scroll to top"
        }
        button { id: "chat-list-align-history", onclick: move |_| align.set(match align() {
                ChatMessageListAlign::Top => ChatMessageListAlign::Bottom,
                ChatMessageListAlign::Bottom => ChatMessageListAlign::Top,
            }), "Toggle top alignment"
        }
        div { style: "height:220px;display:flex;flex-direction:column",
            ChatLayout { id: "chat-list-history-layout",
                composer: rsx! {
                    button { id: "chat-list-append-history", onclick: move |_| newest += 1, "Append reply" }
                },
                ChatMessageList { id: "chat-list-history", align: align(),
                    scroll_to_top_action: is_enabled().then_some(load_older),
                    history_loading_label: "Loading older messages",
                    for index in oldest()..=newest() {
                        ChatMessage { key: "{index}", sender: ChatMessageSender::Assistant,
                            ChatMessageBubble { "Reply {index}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn ChatMessageListExamples() -> Element {
    let mut is_streaming = use_signal(|| false);
    rsx! {
        Theme { theme: ThemeName::NEUTRAL,
        section { id: "chat-message-list-examples",
            h2 { "ChatMessageList" }
            VStack { id: "chat-list-basic-recipe", style: "max-width:600px;height:100%",
                ChatMessageList { id: "chat-list-showcase",
                    ChatSystemMessage { variant: ChatSystemMessageVariant::Divider, "March 15, 2026" }
                    ChatMessage { sender: ChatMessageSender::User,
                        ChatMessageBubble { metadata: message_time(0, Some(ChatMessageStatus::Read)), "How should I structure a monorepo?" }
                    }
                    ChatMessage { sender: ChatMessageSender::Assistant,
                        ChatMessageBubble { metadata: message_time(15, None), "Use workspaces with a shared packages directory. Keep each package focused on a single concern." }
                    }
                    ChatMessage { sender: ChatMessageSender::User,
                        ChatMessageBubble { metadata: message_time(60, Some(ChatMessageStatus::Delivered)), "Should I use Yarn or pnpm for that?" }
                    }
                }
            }
            div { style: "max-width:500px",
                h3 { "ChatMessageList — Density" }
                div { id: "chat-list-density",
                    VStack { id: "chat-list-density-recipe", gap: SpacingStep::Four, style: "max-width:500px",
                        for (index, (label, density)) in [
                            ("Compact", ChatDensity::Compact),
                            ("Balanced", ChatDensity::Balanced),
                            ("Spacious", ChatDensity::Spacious),
                        ].into_iter().enumerate() {
                            Fragment { key: "{label}",
                                if index > 0 { Divider {} }
                                VStack { gap: SpacingStep::Two,
                                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{label}" }
                                    VStack { style: "flex:1;min-height:0",
                                        DensityTranscript { density }
                                    }
                                }
                            }
                        }
                    }
                    div { "data-local-extension": "independent-gap",
                        h4 { "Compact with a larger row gap (separate diagnostic)" }
                        DensityTranscript { density: ChatDensity::Compact, gap: SpacingStep::Five }
                    }
                }
                h3 { "ChatMessageList — Full Featured" }
                FullFeatured {}
                h3 { "Alignment and streaming" }
                button { id: "chat-list-toggle", onclick: move |_| is_streaming.toggle(), "Toggle streaming" }
                div { style: "display:flex;height:120px;overflow:auto",
                    ChatMessageList { id: "chat-list-top", align: ChatMessageListAlign::Top, gap: SpacingStep::One, is_streaming: is_streaming(),
                        if is_streaming() { "Starting at…" } else { "Starting at the top" }
                    }
                }
                div { style: "display:flex;height:120px;overflow:auto",
                    ChatMessageList { id: "chat-list-bottom", gap: SpacingStep::One, "Resting at the bottom" }
                }
                ChatMessageList { id: "chat-list-empty", empty_state: rsx! { "No messages yet" } }
                h3 { "Older messages" }
                HistoryTranscript {}
                DensityDiagnostics {}
            }
        }
        }
    }
}
