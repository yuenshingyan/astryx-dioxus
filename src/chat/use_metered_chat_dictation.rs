#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;

use crate::i18n::use_locale;

use super::chat_dictation_button::ChatDictationState;

#[cfg(target_arch = "wasm32")]
mod audio;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
use self::browser::{MeteredRecognition, RecognitionUpdate, Transcript};

/// Callbacks and feedback for browser dictation in a chat composer.
#[derive(Clone, Copy, Default)]
pub struct ChatDictationOptions {
    /// Receives each final transcript segment. The caller applies it to the draft.
    pub on_result: Option<EventHandler<String>>,
    /// Receives the browser's recognition error code.
    pub on_error: Option<EventHandler<String>>,
    /// Plays short start and stop cues when browser audio is available.
    pub has_sounds: bool,
}

/// Browser dictation state and action, owned by the calling component's hook.
pub struct ChatDictation {
    /// Whether dictation is supported, idle, or listening with live meter samples.
    pub state: ChatDictationState,
    /// Starts recognition or stops the current session and lets it finish reporting results.
    pub toggle: EventHandler<()>,
    /// Whether the recognizer currently detects speech.
    pub is_speaking: bool,
    /// Uncommitted text from the current recognition session.
    pub interim_transcript: String,
}

/// Connects to SpeechRecognition (including its prefixed form) after mounting.
/// Pass `state` and `toggle` to the dictation button in the composer's send actions.
/// Until a browser reports support, the result is unsupported, including during SSR.
pub fn use_metered_chat_dictation(options: ChatDictationOptions) -> ChatDictation {
    let locale = use_locale();
    let reading = use_signal(|| (ChatDictationState::Unsupported, false));
    let interim = use_signal(String::new);
    #[cfg(target_arch = "wasm32")]
    let toggle = {
        let mut reading = reading;
        let mut interim = interim;
        let mut controller = use_signal(|| None::<Rc<MeteredRecognition>>);
        let update = use_callback(move |update: RecognitionUpdate| {
            let next = update
                .meter
                .map_or((ChatDictationState::Idle, false), |meter| {
                    (
                        ChatDictationState::Listening {
                            volume: meter.levels.volume,
                            bands: meter.levels.bands,
                        },
                        meter.is_speaking,
                    )
                });
            if *reading.peek() != next {
                reading.set(next);
            }
            match update.transcript {
                Some(Transcript::Final(text)) => {
                    interim.set(String::new());
                    if let Some(on_result) = options.on_result {
                        on_result.call(text);
                    }
                }
                Some(Transcript::Interim(text)) => interim.set(text),
                None if update.meter.is_none() && !interim.peek().is_empty() => {
                    interim.set(String::new());
                }
                None => {}
            }
            if let Some(code) = update.error
                && let Some(on_error) = options.on_error
            {
                on_error.call(code);
            }
        });
        use_effect(move || {
            if let Some(current) = MeteredRecognition::new(update) {
                controller.set(Some(current));
                reading.set((ChatDictationState::Idle, false));
            }
        });
        use_drop(move || {
            if let Some(current) = controller.replace(None) {
                current.dispose();
            }
        });
        use_callback(move |()| {
            let current = controller.peek().clone();
            if let Some(current) = current {
                current.toggle(&locale, options.has_sounds);
            }
        })
    };
    #[cfg(not(target_arch = "wasm32"))]
    let toggle = {
        let _ = (locale, options);
        use_callback(|()| {})
    };
    let (state, is_speaking) = reading();
    ChatDictation {
        state,
        toggle,
        is_speaking,
        interim_transcript: interim(),
    }
}
