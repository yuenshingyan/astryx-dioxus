use dioxus::prelude::*;

use super::chat_composer_input::ChatComposerInputHandle;
use super::use_speech_recognition::{SpeechRecognition, use_speech_recognition};

/// Preview speech without changing the draft, then insert each finalized
/// phrase at the input selection. Uses the internationalization provider locale.
pub fn use_chat_dictation(input_ref: Signal<Option<ChatComposerInputHandle>>) -> SpeechRecognition {
    use_speech_recognition(None, move |phrase| {
        if let Some(input) = *input_ref.peek() {
            input.insert_dictation(phrase);
        }
    })
}
