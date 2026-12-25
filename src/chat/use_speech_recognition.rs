#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;

use crate::i18n::use_locale;

#[cfg(target_arch = "wasm32")]
pub(super) mod browser;
#[cfg(target_arch = "wasm32")]
use self::browser::{RecognitionUpdate, SpeechController};

/// Browser speech recognition state and controls. Unsupported renderers stay idle.
#[derive(Clone, Copy, PartialEq)]
pub struct SpeechRecognition {
    status: Signal<RecognitionStatus>,
    interim: Signal<String>,
    #[cfg(target_arch = "wasm32")]
    controller: Signal<Option<Rc<SpeechController>>>,
}

#[derive(Clone, Copy, PartialEq)]
enum RecognitionStatus {
    Unsupported,
    #[cfg(target_arch = "wasm32")]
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
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self
            .controller
            .try_peek()
            .ok()
            .and_then(|slot| slot.clone())
        {
            controller.toggle();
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
    let status = use_signal(|| RecognitionStatus::Unsupported);
    let interim = use_signal(String::new);
    #[cfg(target_arch = "wasm32")]
    let controller = {
        let on_result = use_callback(on_result);
        let mut status = status;
        let mut interim = interim;
        let mut controller = use_signal(|| None::<Rc<SpeechController>>);
        let update = use_callback(move |event| match event {
            RecognitionUpdate::Ready => {
                interim.set(String::new());
                status.set(RecognitionStatus::Ready);
            }
            RecognitionUpdate::Listening => status.set(RecognitionStatus::Listening),
            RecognitionUpdate::Interim(text) => interim.set(text),
            RecognitionUpdate::Final(text) => on_result.call(text),
        });
        use_effect(use_reactive((&language,), move |(language,)| {
            let current = controller.peek().clone();
            if let Some(current) = current {
                current.set_language(language);
            } else if let Some(current) = SpeechController::new(language, update) {
                controller.set(Some(current));
                update.call(RecognitionUpdate::Ready);
            }
        }));
        use_drop(move || {
            if let Some(current) = controller.replace(None) {
                current.dispose();
            }
        });
        controller
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (language, on_result);
    SpeechRecognition {
        status,
        interim,
        #[cfg(target_arch = "wasm32")]
        controller,
    }
}
