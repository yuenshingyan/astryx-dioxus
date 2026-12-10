use dioxus::prelude::*;

use astryx_dioxus::{
    ButtonSize, ButtonVariant, ChatComposer, ChatComposerDrawer, ChatComposerInput, DropdownMenu,
    DropdownMenuButton, DropdownMenuItem, Icon, IconButton, ProgressBar, ProgressBarState, Token,
};

const FULL_FEATURED_FILES: [&str; 5] = [
    "design-spec.pdf",
    "requirements.docx",
    "wireframes.fig",
    "api-spec.yaml",
    "user-research.csv",
];

const ATTACHMENT_FILES: [&str; 6] = [
    "feature-prd.docx",
    "2026-roadmap.pdf",
    "user-flow.fig",
    "launch-plan.docx",
    "user-feedback.csv",
    "analytics-kpis.csv",
];

#[component]
pub(super) fn ChatComposerExamples() -> Element {
    let mut attachments = use_signal(|| ATTACHMENT_FILES.to_vec());
    let mut message = use_signal(String::new);
    let mut is_running = use_signal(|| false);
    let mut controlled_draft = use_signal(|| "Initial draft".to_owned());
    let mut controlled_change = use_signal(String::new);
    let mut controlled_submit = use_signal(String::new);
    let mut fixed_submit = use_signal(String::new);
    let mut fixed_change = use_signal(|| "No change requested".to_owned());
    rsx! {
        section { id: "chat-composer-examples",
            h2 { "Chat Composer" }
            div { id: "chat-composer-showcase", style: "inline-size:450px;max-inline-size:100%",
                ChatComposer { placeholder: "Type a message…", is_stop_shown: is_running(),
                    is_disabled: is_running(),
                    on_submit: move |text| { message.set(text); is_running.set(true); },
                    on_stop: move |_| is_running.set(false),
                }
                output { "{message()}" }
            }
            FooterActionsRecipe {}
            FullFeaturedRecipe {}
            h3 { "ChatComposer — Attachments" }
            div { id: "chat-composer-attachments", style: "inline-size:450px;max-inline-size:100%",
                ChatComposer { on_submit: move |text| message.set(text),
                    drawer: rsx! {
                        ChatComposerDrawer { count: attachments.read().len() as u32,
                            for file in attachments.read().clone() {
                                Token { key: "{file}", label: file,
                                    remove_label: format!("Remove {file}"),
                                    on_remove: move |_| attachments.write().retain(|name| *name != file),
                                }
                            }
                        }
                    },
                }
            }
            div { id: "chat-composer-custom-slots", style: "max-inline-size:450px",
                h3 { "Caller-rendered slots (context integration pending)" }
                ChatComposer { on_submit: |_| {},
                    drawer: rsx! { span { "data-slot": "drawer", "Drawer" } },
                    header_actions: rsx! { button { r#type: "button", "data-slot": "header-actions", "Attach" } },
                    header_context: rsx! { span { "data-slot": "header-context", "Context" } },
                    input: rsx! { input { "data-slot": "input", "aria-label": "Caller input" } },
                    footer_actions: rsx! { button { r#type: "button", "data-slot": "footer-actions", "Tools" } },
                    send_actions: rsx! { button { r#type: "button", "data-slot": "send-actions", "Voice" } },
                    send_button: rsx! { button { r#type: "button", "data-slot": "send-button", "Caller send" } },
                }
            }
            div { id: "chat-composer-controlled", style: "max-inline-size:450px",
                h3 { "Caller-owned draft" }
                ChatComposer {
                    value: controlled_draft(),
                    on_change: move |text: String| {
                        controlled_change.set(text.clone());
                        controlled_draft.set(text);
                    },
                    on_submit: move |text| controlled_submit.set(text),
                }
                button { r#type: "button", onclick: move |_| controlled_draft.set("Replaced by owner".to_owned()),
                    "Replace draft"
                }
                output { "data-change": true, "{controlled_change()}" }
                output { "data-submit": true, "{controlled_submit()}" }
            }
            SimpleRecipe {}
            StreamingRecipe {}
            div { id: "chat-composer-fixed", style: "max-inline-size:450px",
                h3 { "Owner defers clear requests" }
                ChatComposer {
                    value: "  Fixed draft  ",
                    on_change: move |text| fixed_change.set(text),
                    on_submit: move |text| fixed_submit.set(text),
                }
                output { "data-change": true, "{fixed_change()}" }
                output { "data-submit": true, "{fixed_submit()}" }
            }
        }
    }
}

#[component]
fn SimpleRecipe() -> Element {
    let mut submitted = use_signal(String::new);
    rsx! {
        div { id: "chat-composer-simple", style: "inline-size:450px;max-inline-size:100%",
            h3 { "ChatComposer — Simple" }
            ChatComposer { on_submit: move |text| submitted.set(text) }
            output { "data-submit": true, "{submitted()}" }
        }
    }
}

#[component]
fn StreamingRecipe() -> Element {
    let mut draft = use_signal(|| "Click the send button to start streaming.".to_owned());
    let mut is_streaming = use_signal(|| false);
    let mut submitted = use_signal(String::new);
    let mut stop_count = use_signal(|| 0_u32);
    rsx! {
        div { id: "chat-composer-streaming", style: "inline-size:450px;max-inline-size:100%",
            h3 { "ChatComposer — Streaming" }
            p { "data-streaming": true,
                if is_streaming() { "Streaming — click stop to cancel" }
                else { "Send a message to start streaming" }
            }
            // Keep the simulated operation caller-owned and stop it explicitly, without a timer.
            ChatComposer {
                value: draft(), on_change: move |text| draft.set(text),
                placeholder: "Send a message to start streaming...",
                on_submit: move |text| { submitted.set(text); is_streaming.set(true); },
                is_stop_shown: is_streaming(),
                on_stop: move |_| { stop_count += 1; is_streaming.set(false); },
            }
            output { "data-submit": true, "{submitted()}" }
            output { "data-stop-count": true, "{stop_count()}" }
        }
    }
}

#[component]
fn ComposerMenus(on_action: EventHandler<String>) -> Element {
    rsx! {
        DropdownMenu {
            button: DropdownMenuButton {
                label: "Auto".to_owned(), variant: ButtonVariant::Ghost,
                size: Some(ButtonSize::Medium), ..DropdownMenuButton::default()
            },
            menu_width: "200px",
            for label in ["Auto", "Model A", "Model B", "Model C"] {
                DropdownMenuItem { key: "{label}", label,
                    onclick: move |_| on_action.call(label.to_owned()),
                }
            }
        }
        DropdownMenu {
            button: DropdownMenuButton {
                label: "Settings".to_owned(), variant: ButtonVariant::Ghost,
                size: Some(ButtonSize::Medium), ..DropdownMenuButton::default()
            },
            menu_width: "200px",
            for label in ["Preferences", "Keyboard shortcuts", "About"] {
                DropdownMenuItem { key: "{label}", label,
                    onclick: move |_| on_action.call(label.to_owned()),
                }
            }
        }
    }
}

#[component]
fn ComposerMic() -> Element {
    // The pinned recipes have an inert mic action, not speech recognition.
    rsx! {
        IconButton { label: "Microphone", variant: ButtonVariant::Ghost,
            size: ButtonSize::Medium, icon: rsx! { Icon { icon: "microphone" } },
        }
    }
}

#[component]
fn FooterActionsRecipe() -> Element {
    let mut action = use_signal(String::new);
    let mut submitted = use_signal(String::new);
    rsx! {
        div { id: "chat-composer-footer-actions", style: "inline-size:450px;max-inline-size:100%",
            h3 { "ChatComposer — Footer Actions" }
            p { "Model selector and settings dropdowns" }
            ChatComposer { on_submit: move |text| submitted.set(text),
                footer_actions: rsx! { ComposerMenus { on_action: move |text| action.set(text) } },
                send_actions: rsx! { ComposerMic {} },
            }
            output { "data-action": true, "{action()}" }
            output { "data-submit": true, "{submitted()}" }
        }
    }
}

#[component]
fn FullFeaturedRecipe() -> Element {
    let mut files = use_signal(|| FULL_FEATURED_FILES.to_vec());
    let mut draft = use_signal(String::new);
    let mut submitted = use_signal(String::new);
    let mut action = use_signal(String::new);
    let mut is_streaming = use_signal(|| false);
    let submit = use_callback(move |text: String| {
        let text = text.trim();
        if !text.is_empty() {
            submitted.set(text.to_owned());
            draft.set(String::new());
            is_streaming.set(true);
        }
    });
    rsx! {
        div { id: "chat-composer-full-featured", style: "inline-size:450px;max-inline-size:100%",
            h3 { "ChatComposer — Full Featured" }
            p { "All slots populated" }
            ChatComposer {
                value: draft(), on_change: move |text| draft.set(text),
                on_submit: move |text| submit.call(text),
                is_stop_shown: is_streaming(), on_stop: move |_| is_streaming.set(false),
                // Explicit caller wiring until the public composer context is ported.
                input: rsx! {
                    ChatComposerInput { label: "Full featured message", placeholder: "Ask me anything...",
                        value: draft(), on_change: move |text| draft.set(text),
                        on_submit: move |text| submit.call(text),
                    }
                },
                drawer: rsx! {
                    ChatComposerDrawer { count: files.read().len() as u32,
                        for file in files.read().clone() {
                            Token { key: "{file}", label: file, remove_label: format!("Remove {file}"),
                                on_remove: move |_| files.write().retain(|name| *name != file),
                            }
                        }
                    }
                },
                header_actions: rsx! {
                    IconButton { label: "Mention", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                        icon: rsx! { Icon { icon: rsx! {
                            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                                circle { cx: "12", cy: "12", r: "4" }
                                path { d: "M16 8v6a2 2 0 0 0 4 0v-2a8 8 0 1 0-3 6.25" }
                            }
                        } } },
                        onclick: move |_| action.set("Demo: a mention picker would open here".to_owned()),
                    }
                    IconButton { label: "Attach file", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                        icon: rsx! { Icon { icon: rsx! {
                            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
                                path { d: "m8 13 7-7a2.5 2.5 0 0 1 3.5 3.5l-9 9a4 4 0 0 1-5.7-5.7l10-10" }
                            }
                        } } },
                        onclick: move |_| action.set("Demo: a file picker would open here".to_owned()),
                    }
                },
                header_context: rsx! {
                    ProgressBar { label: "Context window", is_label_hidden: true,
                        state: ProgressBarState::value(50.0), style: "inline-size:7rem",
                    }
                },
                footer_actions: rsx! { ComposerMenus { on_action: move |text| action.set(text) } },
                send_actions: rsx! { ComposerMic {} },
            }
            output { "data-action": true, "{action()}" }
            output { "data-submit": true, "{submitted()}" }
        }
    }
}
