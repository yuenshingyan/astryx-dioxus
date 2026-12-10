use dioxus::prelude::*;

use astryx_dioxus::{ChatComposer, ChatComposerDrawer, Token};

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
            div { style: "inline-size:450px;max-inline-size:100%",
                ChatComposer { placeholder: "Type a message…", is_stop_shown: is_running(),
                    is_disabled: is_running(),
                    on_submit: move |text| { message.set(text); is_running.set(true); },
                    on_stop: move |_| is_running.set(false),
                }
                output { "{message()}" }
            }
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
