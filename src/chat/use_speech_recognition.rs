use dioxus::prelude::*;

use crate::i18n::use_locale;

/// Browser speech recognition state and controls. Unsupported renderers stay idle.
#[derive(Clone, Copy, PartialEq)]
pub struct SpeechRecognition {
    status: Signal<RecognitionStatus>,
    interim: Signal<String>,
    controller: Signal<Option<document::Eval>>,
}

#[derive(Clone, Copy, PartialEq)]
enum RecognitionStatus {
    Unsupported,
    Ready,
    Listening,
}

impl SpeechRecognition {
    /// Whether the renderer reports a speech recognition implementation.
    pub fn is_supported(self) -> bool {
        self.status() != RecognitionStatus::Unsupported
    }

    /// Whether the browser is currently listening.
    pub fn is_listening(self) -> bool {
        self.status() == RecognitionStatus::Listening
    }

    /// The current uncommitted transcript, which may change or disappear.
    pub fn interim_transcript(self) -> String {
        (self.interim)()
    }

    /// Start or gracefully stop recognition. This is inert when unsupported.
    pub fn toggle(self) {
        if let Some(eval) = *self.controller.peek() {
            let _ = eval.send(("toggle", ""));
        }
    }

    fn status(self) -> RecognitionStatus {
        (self.status)()
    }
}

/// Recognize speech using the provider locale unless a language is supplied.
/// `on_result` receives only nonempty, finalized phrases.
pub fn use_speech_recognition(
    language: Option<String>,
    on_result: impl FnMut(String) + 'static,
) -> SpeechRecognition {
    let provider_locale = use_locale();
    let language = language.unwrap_or(provider_locale);
    let on_result = use_callback(on_result);
    let mut status = use_signal(|| RecognitionStatus::Unsupported);
    let mut interim = use_signal(String::new);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_effect(use_reactive((&language,), move |(language,)| {
        let eval = if let Some(eval) = *controller.peek() {
            eval
        } else {
            let mut eval = document::eval(include_str!("use_speech_recognition.js"));
            controller.set(Some(eval));
            spawn(async move {
                while let Ok((action, text)) = eval.recv::<(String, String)>().await {
                    match action.as_str() {
                        "ready" => {
                            interim.set(String::new());
                            status.set(RecognitionStatus::Ready);
                        }
                        "listening" => status.set(RecognitionStatus::Listening),
                        "interim" => interim.set(text),
                        "final" => on_result.call(text),
                        _ => break,
                    }
                }
            });
            eval
        };
        let _ = eval.send(("language", language));
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(("dispose", ""));
        }
    });
    SpeechRecognition {
        status,
        interim,
        controller,
    }
}
