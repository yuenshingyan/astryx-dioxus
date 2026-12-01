use dioxus::prelude::*;

use astryx_dioxus::{
    ChatComposer, ChatDictationButton, ChatDictationButtonSize, ChatDictationOptions,
    ChatDictationState, use_metered_chat_dictation as use_chat_dictation,
};

#[component]
fn DictationComposer(id: &'static str, is_showcase: bool) -> Element {
    let mut draft = use_signal(String::new);
    let mut submitted = use_signal(|| 0u32);
    let mut has_error = use_signal(|| false);
    let on_result = use_callback(move |text: String| {
        let text = text.trim();
        if !text.is_empty() {
            draft.with_mut(|draft| {
                if !draft.is_empty() && !draft.ends_with(char::is_whitespace) {
                    draft.push(' ');
                }
                draft.push_str(text);
            });
        }
    });
    let dictation = use_chat_dictation(ChatDictationOptions {
        on_result: Some(on_result),
        on_error: Some(use_callback(move |_| has_error.set(true))),
        has_sounds: is_showcase,
    });
    let toggle = dictation.toggle;
    rsx! {
        div { id, style: "inline-size:450px;max-inline-size:100%",
            if is_showcase {
                p { "Click the microphone to start dictating. Speech is transcribed into the input." }
            }
            ChatComposer {
                placeholder: "Write a message",
                value: draft(),
                on_change: move |text| draft.set(text),
                on_submit: move |_| submitted += 1,
                send_actions: rsx! {
                    ChatDictationButton {
                        dictation: dictation.state,
                        on_toggle: move |_| {
                            has_error.set(false);
                            toggle.call(());
                        },
                    }
                },
            }
            if !dictation.interim_transcript.is_empty() {
                p { "Interim: {dictation.interim_transcript}" }
            }
            if is_showcase {
                {match dictation.state {
                    ChatDictationState::Unsupported => rsx! {
                        p { "Speech recognition is not supported in this browser." }
                    },
                    ChatDictationState::Listening { volume, .. } => rsx! {
                        p {
                            if dictation.is_speaking { "Speaking detected" } else { "Listening…" }
                            " "
                            meter { min: 0, max: 100, value: (volume * 200.0).min(100.0).round() as i32, "aria-label": "Microphone volume" }
                        }
                    },
                    ChatDictationState::Idle => rsx! {},
                }}
            }
            if has_error() {
                p { role: "status", "Speech recognition could not complete. You can still type your message." }
            }
            if submitted() > 0 {
                output { "Messages sent: {submitted()}" }
            }
        }
    }
}

#[component]
fn DictationMeterPreview() -> Element {
    let mut is_listening = use_signal(|| false);
    let mut submitted = use_signal(|| 0u32);
    let dictation = if is_listening() {
        ChatDictationState::Listening {
            bands: [0.0, 0.02, 0.12, 0.2, 0.06],
            volume: 0.25,
        }
    } else {
        ChatDictationState::Idle
    };
    rsx! {
        div { id: "dictation-meter-preview",
            ChatComposer {
                on_submit: move |_| submitted += 1,
                send_actions: rsx! {
                    ChatDictationButton {
                        id: "dictation-basic",
                        size: ChatDictationButtonSize::Small,
                        label: "Toggle microphone preview",
                        dictation, on_toggle: move |_| is_listening.toggle(),
                    }
                    ChatDictationButton {
                        id: "dictation-unsupported",
                        dictation: ChatDictationState::Unsupported,
                        is_hidden_when_unsupported: false,
                        on_toggle: |_| {},
                    }
                },
            }
            if submitted() > 0 {
                output { "Messages sent: {submitted()}" }
            }
        }
    }
}

#[component]
pub(super) fn ChatDictationButtonExamples() -> Element {
    rsx! {
        section { id: "chat-dictation-button-examples",
            h2 { "Chat Dictation Button" }
            h3 { "ChatDictationButton — Basic" }
            DictationComposer { id: "dictation-live-basic", is_showcase: false }
            h3 { "ChatDictationButton" }
            DictationComposer { id: "dictation-live-showcase", is_showcase: true }
            h3 { "Meter and unsupported states" }
            p { "This preview uses fixed meter samples without accessing your microphone." }
            DictationMeterPreview {}
        }
    }
}
