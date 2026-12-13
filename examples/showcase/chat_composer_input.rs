use dioxus::html::FileData;
use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, ChatComposer, ChatComposerInput, ChatComposerInputHandle,
    InternationalizationProvider, Text, TextColor, TextType, use_chat_dictation,
    use_speech_recognition,
};

#[component]
pub(super) fn ChatComposerInputExamples() -> Element {
    let mut submitted = use_signal(String::new);
    rsx! {
        section { id: "chat-composer-input-examples",
            h2 { "Chat Composer Input" }
            div { style: "inline-size:450px;max-inline-size:100%",
                ChatComposer { input_label: "Message", placeholder: "Ask me anything about Astryx...",
                    on_submit: move |message| submitted.set(message),
                }
                output { "{submitted()}" }
            }
        }
        ClosureInteractionsExample {}
        ControlledExample {}
        DisabledExample {}
        InternationalizationProvider { locale: "fr-FR",
            DictationExample {}
        }
        SpeechExample {}
    }
}

#[component]
fn ClosureInteractionsExample() -> Element {
    let input_ref = use_signal(|| None::<ChatComposerInputHandle>);
    let mut is_claimed = use_signal(|| false);
    let mut pasted = use_signal(String::new);
    let mut files = use_signal(String::new);
    let mut readback = use_signal(String::new);
    rsx! {
        section { id: "chat-composer-input-closure",
            h3 { "Paste, attachments and text handle" }
            ChatComposerInput {
                label: "Closure message", handle_ref: input_ref,
                on_paste: move |text| {
                    pasted.set(text);
                    is_claimed()
                },
                on_files: move |attachments: Vec<FileData>| {
                    files.set(attachments.iter().map(|file| file.name()).collect::<Vec<_>>().join(","));
                },
            }
            button { r#type: "button", "data-action": "claim", onclick: move |_| is_claimed.set(true), "Claim paste" }
            button { r#type: "button", "data-action": "insert", onclick: move |_| {
                if let Some(handle) = input_ref() { handle.insert_text("inserted"); }
            }, "Insert text" }
            button { r#type: "button", "data-action": "focus", onclick: move |_| {
                if let Some(handle) = input_ref() { handle.focus(); }
            }, "Focus input" }
            button { r#type: "button", "data-action": "read", onclick: move |_| {
                if let Some(handle) = input_ref() { readback.set(handle.get_value()); }
            }, "Read value" }
            output { "data-result": "paste", "{pasted}" }
            output { "data-result": "files", "{files}" }
            output { "data-result": "value", "{readback}" }
        }
    }
}

#[component]
fn ControlledExample() -> Element {
    let mut value = use_signal(String::new);
    rsx! {
        section { id: "chat-composer-input-controlled", style: "inline-size:450px;max-inline-size:100%",
            h3 { "ChatComposerInput — Controlled" }
            ChatComposer {
                input_label: "Message input", value: value(),
                on_change: move |next| value.set(next),
                on_submit: move |_| value.set(String::new()),
            }
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Value: {value():?}" }
        }
    }
}

#[component]
fn DisabledExample() -> Element {
    rsx! {
        section { id: "chat-composer-input-disabled", style: "inline-size:450px;max-inline-size:100%",
            h3 { "ChatComposerInput — Disabled" }
            ChatComposer { input_label: "Message input", placeholder: "Input is disabled", is_disabled: true, on_submit: |_| {} }
        }
    }
}

#[component]
fn DictationExample() -> Element {
    let input_ref = use_signal(|| None::<ChatComposerInputHandle>);
    let dictation = use_chat_dictation(input_ref);
    let interim = dictation.interim_transcript();
    let is_listening = dictation.is_listening();
    let is_supported = dictation.is_supported();
    let status = speech_status(is_supported, is_listening);
    rsx! {
        section { id: "chat-composer-input-dictation", style: "inline-size:450px;max-inline-size:100%",
            h3 { "useChatDictation — Voice input" }
            p { role: "status", "{status}" }
            ChatComposerInput { handle_ref: input_ref, label: "Message" }
            if !interim.is_empty() {
                div { "aria-hidden": "true", Text { color: TextColor::SECONDARY, "{interim}" } }
            }
            Button { label: if is_listening { "Stop" } else { "Start" }, variant: ButtonVariant::Secondary,
                is_disabled: !is_supported, onclick: move |_| dictation.toggle(),
            }
        }
    }
}

#[component]
fn SpeechExample() -> Element {
    let mut said = use_signal(String::new);
    let speech = use_speech_recognition(None, move |phrase| {
        let mut said = said.write();
        if !said.is_empty() {
            said.push(' ');
        }
        said.push_str(&phrase);
    });
    let transcript = [said(), speech.interim_transcript()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let is_listening = speech.is_listening();
    let is_supported = speech.is_supported();
    let status = speech_status(is_supported, is_listening);
    rsx! {
        section { id: "chat-composer-input-speech-recognition",
            h3 { "useSpeechRecognition — Transcript" }
            p { role: "status", "{status}" }
            Text { color: TextColor::SECONDARY,
                if transcript.is_empty() { "No transcript yet" } else { "{transcript}" }
            }
            Button { label: if is_listening { "Stop" } else { "Start" }, variant: ButtonVariant::Secondary,
                is_disabled: !is_supported, onclick: move |_| speech.toggle(),
            }
        }
    }
}

fn speech_status(is_supported: bool, is_listening: bool) -> &'static str {
    if !is_supported {
        "This browser has no speech recognition"
    } else if is_listening {
        "Listening"
    } else {
        "Ready"
    }
}
