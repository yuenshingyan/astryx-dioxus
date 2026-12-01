use dioxus::prelude::*;

use crate::i18n::use_locale;

use super::chat_dictation_button::ChatDictationState;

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

// The browser sends a session snapshot, with optional transcript or error events.
type RecognitionUpdate = (
    bool,
    Option<(bool, f32, [f32; 5])>,
    Option<(bool, String)>,
    Option<String>,
);

/// Connects to SpeechRecognition (including its prefixed form) after mounting.
/// Pass `state` and `toggle` to the dictation button in the composer's send actions.
/// Until a browser reports support, the result is unsupported, including during SSR.
pub fn use_metered_chat_dictation(options: ChatDictationOptions) -> ChatDictation {
    let locale = use_locale();
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut reading = use_signal(|| (ChatDictationState::Unsupported, false));
    let mut interim = use_signal(String::new);
    let on_result = use_callback(move |text| {
        if let Some(result) = options.on_result {
            result.call(text);
        }
    });
    let on_error = use_callback(move |code| {
        if let Some(error) = options.on_error {
            error.call(code);
        }
    });
    use_effect(move || {
        let mut eval = document::eval(include_str!("use_metered_speech_recognition.js"));
        controller.set(Some(eval));
        spawn(async move {
            while let Ok((is_supported, meter, transcript, error)) =
                eval.recv::<RecognitionUpdate>().await
            {
                if !is_supported {
                    break;
                }
                let next = match meter {
                    Some((is_speaking, volume, bands)) => {
                        (ChatDictationState::Listening { volume, bands }, is_speaking)
                    }
                    None => (ChatDictationState::Idle, false),
                };
                if *reading.peek() != next {
                    reading.set(next);
                }
                match transcript {
                    Some((true, text)) => {
                        interim.set(String::new());
                        on_result.call(text);
                    }
                    Some((false, text)) => interim.set(text),
                    None if meter.is_none() && !interim.peek().is_empty() => {
                        interim.set(String::new());
                    }
                    None => {}
                }
                if let Some(code) = error {
                    on_error.call(code);
                }
            }
            reading.set((ChatDictationState::Unsupported, false));
            interim.set(String::new());
            controller.set(None);
        });
    });
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(Option::<()>::None);
        }
    });
    let toggle = use_callback(move |()| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(Some((&locale, options.has_sounds)));
        }
    });
    let (state, is_speaking) = reading();
    ChatDictation {
        state,
        toggle,
        is_speaking,
        interim_transcript: interim(),
    }
}
