use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::closure::Closure;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Function, Promise, Reflect};

use astryx_dioxus::{
    ButtonSize, ButtonVariant, ChatMessage, ChatMessageBubble, ChatMessageList,
    ChatMessageMetadata, ChatMessageSender, ChatMessageStatus, HStack, Icon, IconButton, IconSize,
    SpacingStep, StackCrossAlignment, Text, TextColor, TextType, Timestamp, TimestampFormat,
    ToastOptions, ToastViewport, use_toast,
};

#[cfg(target_arch = "wasm32")]
use super::demo_async::wait_for;

const REVENUE_MESSAGE: &str = "Q1 revenue reached $2.4B, up 18% year-over-year. Enterprise subscriptions drove 62% of the growth, while ad revenue held steady at $890M.";
const CANARY_MESSAGE: &str =
    "The canary at 11:42 AM caused a memory spike. Rolled back at 11:58 AM.";

#[derive(Clone, Copy, PartialEq)]
enum FooterAction {
    Copy(&'static str),
    Retry,
    ThumbsUp,
    ThumbsDown,
}

impl FooterAction {
    fn label(self) -> &'static str {
        match self {
            Self::Copy(_) => "Copy",
            Self::Retry => "Retry",
            Self::ThumbsUp => "Good response",
            Self::ThumbsDown => "Bad response",
        }
    }

    fn icon(self) -> Element {
        // Heroicons 24 outline artwork used by the pinned templates.
        let path_data = match self {
            Self::Copy(_) => {
                "M8.25 7.5V6.108c0-1.135.845-2.098 1.976-2.192.373-.03.748-.057 1.123-.08M15.75 18H18a2.25 2.25 0 0 0 2.25-2.25V6.108c0-1.135-.845-2.098-1.976-2.192a48.424 48.424 0 0 0-1.123-.08M15.75 18.75v-1.875a3.375 3.375 0 0 0-3.375-3.375h-1.5a1.125 1.125 0 0 1-1.125-1.125v-1.5A3.375 3.375 0 0 0 6.375 7.5H5.25m11.9-3.664A2.251 2.251 0 0 0 15 2.25h-1.5a2.251 2.251 0 0 0-2.15 1.586m5.8 0c.065.21.1.433.1.664v.75h-6V4.5c0-.231.035-.454.1-.664M6.75 7.5H4.875c-.621 0-1.125.504-1.125 1.125v12c0 .621.504 1.125 1.125 1.125h9.75c.621 0 1.125-.504 1.125-1.125V16.5a9 9 0 0 0-9-9Z"
            }
            Self::Retry => {
                "M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"
            }
            Self::ThumbsUp => {
                "M6.633 10.25c.806 0 1.533-.446 2.031-1.08a9.041 9.041 0 0 1 2.861-2.4c.723-.384 1.35-.956 1.653-1.715a4.498 4.498 0 0 0 .322-1.672V2.75a.75.75 0 0 1 .75-.75 2.25 2.25 0 0 1 2.25 2.25c0 1.152-.26 2.243-.723 3.218-.266.558.107 1.282.725 1.282m0 0h3.126c1.026 0 1.945.694 2.054 1.715.045.422.068.85.068 1.285a11.95 11.95 0 0 1-2.649 7.521c-.388.482-.987.729-1.605.729H13.48c-.483 0-.964-.078-1.423-.23l-3.114-1.04a4.501 4.501 0 0 0-1.423-.23H5.904m10.598-9.75H14.25M5.904 18.5c.083.205.173.405.27.602.197.4-.078.898-.523.898h-.908c-.889 0-1.713-.518-1.972-1.368a12 12 0 0 1-.521-3.507c0-1.553.295-3.036.831-4.398C3.387 9.953 4.167 9.5 5 9.5h1.053c.472 0 .745.556.5.96a8.958 8.958 0 0 0-1.302 4.665c0 1.194.232 2.333.654 3.375Z"
            }
            Self::ThumbsDown => {
                "M7.498 15.25H4.372c-1.026 0-1.945-.694-2.054-1.715a12.137 12.137 0 0 1-.068-1.285c0-2.848.992-5.464 2.649-7.521C5.287 4.247 5.886 4 6.504 4h4.016a4.5 4.5 0 0 1 1.423.23l3.114 1.04a4.5 4.5 0 0 0 1.423.23h1.294M7.498 15.25c.618 0 .991.724.725 1.282A7.471 7.471 0 0 0 7.5 19.75 2.25 2.25 0 0 0 9.75 22a.75.75 0 0 0 .75-.75v-.633c0-.573.11-1.14.322-1.672.304-.76.93-1.33 1.653-1.715a9.04 9.04 0 0 0 2.86-2.4c.498-.634 1.226-1.08 2.032-1.08h.384m-10.253 1.5H9.7m8.075-9.75c.01.05.027.1.05.148.593 1.2.925 2.55.925 3.977 0 1.487-.36 2.89-.999 4.125m.023-8.25c-.076-.365.183-.75.575-.75h.908c.889 0 1.713.518 1.972 1.368.339 1.11.521 2.287.521 3.507 0 1.553-.295 3.036-.831 4.398-.306.774-1.086 1.227-1.918 1.227h-1.053c-.472 0-.745-.556-.5-.96a8.95 8.95 0 0 0 .303-.54"
            }
        };
        rsx! {
            Icon { size: IconSize::Small, icon: rsx! {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
                    stroke_width: "1.5", stroke_linejoin: "round", stroke_linecap: "round",
                    path { d: path_data }
                }
            } }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn write_clipboard(message: &str) -> impl std::future::Future<Output = bool> + use<> {
    fn start_write(message: &str) -> Option<Promise> {
        let window = web_sys::window()?;
        let navigator = Reflect::get(window.as_ref(), &JsValue::from_str("navigator")).ok()?;
        let clipboard = Reflect::get(&navigator, &JsValue::from_str("clipboard")).ok()?;
        let write = Reflect::get(&clipboard, &JsValue::from_str("writeText"))
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        write
            .call1(&clipboard, &JsValue::from_str(message))
            .ok()?
            .dyn_into::<Promise>()
            .ok()
    }

    let result = start_write(message).and_then(|promise| {
        let then = Reflect::get(promise.as_ref(), &JsValue::from_str("then"))
            .ok()?
            .dyn_into::<Function>()
            .ok()?;

        // Clipboard writes cannot be canceled. Browser-owned reactions hold only
        // weak settlement handles, so they do not retain the demo task on unmount.
        let (settle, result) = wait_for(None);
        let success = settle.clone();
        let resolve = Closure::once_aborting(move || success(true)).into_js_value();
        let reject = Closure::once_aborting(move || settle(false)).into_js_value();
        then.call2(promise.as_ref(), &resolve, &reject).ok()?;
        Some(result)
    });
    async move {
        match result {
            Some(result) => result.await == Some(true),
            None => false,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_clipboard(_message: &str) -> std::future::Ready<bool> {
    std::future::ready(false)
}

#[component]
fn FooterButton(action: FooterAction) -> Element {
    let show = use_toast();
    rsx! {
        IconButton { label: action.label(), icon: action.icon(), size: ButtonSize::Small,
            variant: ButtonVariant::Ghost,
            onclick: move |_| {
                let Some(show) = &show else { return; };
                let message = match action {
                    FooterAction::Copy(message) => {
                        let show = show.clone();
                        let write = write_clipboard(message);
                        spawn(async move {
                            let has_copied = write.await;
                            let feedback = if has_copied { "Copied" } else { "Could not copy" };
                            show(ToastOptions::new(rsx! { "{feedback}" }));
                        });
                        return;
                    }
                    FooterAction::Retry => "Demo: the answer would be generated again here",
                    FooterAction::ThumbsUp => "Demo: your thumbs-up would be sent here",
                    FooterAction::ThumbsDown => "Demo: your thumbs-down would be sent here",
                };
                show(ToastOptions::new(rsx! { "{message}" }));
            },
        }
    }
}

#[component]
fn FeedbackFooter(message: &'static str, model: &'static str) -> Element {
    rsx! {
        HStack { gap: SpacingStep::One, align: StackCrossAlignment::Center,
            FooterButton { action: FooterAction::Copy(message) }
            FooterButton { action: FooterAction::Retry }
            FooterButton { action: FooterAction::ThumbsUp }
            FooterButton { action: FooterAction::ThumbsDown }
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                "{model}"
            }
        }
    }
}

fn absolute_time(value: i64) -> Element {
    rsx! { Timestamp { value, format: TimestampFormat::Time } }
}

#[component]
fn ChatMessageMetadataShowcase() -> Element {
    rsx! {
        ChatMessageList { id: "chat-metadata-showcase", style: "max-width:600px",
            ChatMessage { sender: ChatMessageSender::Assistant,
                ChatMessageBubble {
                    metadata: rsx! { ChatMessageMetadata { id: "chat-metadata-error",
                        timestamp: absolute_time(1_773_585_000), status: ChatMessageStatus::Error,
                        footer: rsx! { HStack { gap: SpacingStep::One, FooterButton { action: FooterAction::Retry } } },
                    } },
                    "Sorry, something went wrong on my end."
                }
            }
            ChatMessage { sender: ChatMessageSender::User,
                ChatMessageBubble {
                    metadata: rsx! { ChatMessageMetadata { id: "chat-metadata-read",
                        timestamp: absolute_time(1_773_585_060), status: ChatMessageStatus::Read,
                    } },
                    "No worries — try again with just the last 24 hours of logs."
                }
            }
            ChatMessage { sender: ChatMessageSender::Assistant,
                ChatMessageBubble {
                    metadata: rsx! { ChatMessageMetadata {
                        timestamp: absolute_time(1_773_585_120),
                        footer: rsx! { FeedbackFooter { message: CANARY_MESSAGE, model: "Claude Opus 4.6" } },
                    } },
                    "{CANARY_MESSAGE}"
                }
            }
        }
    }
}

#[component]
fn ChatMessageMetadataTimestamps() -> Element {
    rsx! {
        ChatMessageList { id: "chat-metadata-timestamps", style: "max-width:500px",
            ChatMessage { sender: ChatMessageSender::User,
                ChatMessageBubble {
                    metadata: rsx! { ChatMessageMetadata { timestamp: absolute_time(1_777_473_000) } },
                    "Thanks — any blockers I should know about?"
                }
            }
            ChatMessage { sender: ChatMessageSender::Assistant,
                ChatMessageBubble {
                    metadata: rsx! { ChatMessageMetadata {
                        timestamp: rsx! { Timestamp { value: 1_777_394_700_i64, format: TimestampFormat::Relative } },
                    } },
                    "Relative timestamps work too — helpful for older messages where the exact time matters less than recency."
                }
            }
        }
    }
}

#[component]
fn ChatMessageMetadataStatus() -> Element {
    rsx! {
        ChatMessageList { id: "chat-metadata-status", style: "max-width:400px",
            for (status, message) in [
                (ChatMessageStatus::Sending, "Deploying the update now…"),
                (ChatMessageStatus::Sent, "Config pushed to staging."),
                (ChatMessageStatus::Delivered, "Verified on the staging cluster."),
                (ChatMessageStatus::Read, "Looks good — promoting to prod."),
                (ChatMessageStatus::Error, "Rollback triggered, checking logs."),
            ] {
                ChatMessage { key: "{message}", sender: ChatMessageSender::User,
                    ChatMessageBubble {
                        metadata: rsx! { ChatMessageMetadata { timestamp: absolute_time(1_777_457_700), status } },
                        "{message}"
                    }
                }
            }
        }
    }
}

#[component]
fn ChatMessageMetadataFooter() -> Element {
    rsx! {
        ChatMessageList { id: "chat-metadata-footer", style: "max-width:500px",
            ChatMessage { sender: ChatMessageSender::User,
                ChatMessageBubble {
                    metadata: rsx! { ChatMessageMetadata {
                        timestamp: absolute_time(1_777_455_660), status: ChatMessageStatus::Read,
                    } },
                    "Summarize the Q1 revenue report."
                }
            }
            ChatMessage { sender: ChatMessageSender::Assistant,
                ChatMessageBubble {
                    metadata: rsx! { ChatMessageMetadata {
                        timestamp: absolute_time(1_777_455_720),
                        footer: rsx! { FeedbackFooter { message: REVENUE_MESSAGE, model: "GPT-4o" } },
                    } },
                    "{REVENUE_MESSAGE}"
                }
            }
        }
    }
}

#[component]
pub(super) fn ChatMessageMetadataExamples() -> Element {
    rsx! {
        section { id: "chat-message-metadata-examples",
            h2 { "ChatMessageMetadata" }
            p { "Absolute example times use UTC. The relative example is based on the viewer’s current time." }
            ToastViewport {
                ChatMessageMetadataShowcase {}
                h3 { "ChatMessageMetadata — Timestamps" }
                ChatMessageMetadataTimestamps {}
                h3 { "ChatMessageMetadata — Status" }
                ChatMessageMetadataStatus {}
                h3 { "ChatMessageMetadata — Footer Actions" }
                ChatMessageMetadataFooter {}
            }
        }
    }
}
