use dioxus::prelude::*;

use astryx_dioxus::ChatComposer;

#[component]
pub(super) fn ChatComposerExamples() -> Element {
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
