use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ChatComposer, ChatDictationButton, ChatDictationButtonSize, ChatDictationOptions,
    ChatDictationState, use_metered_chat_dictation,
};

#[test]
fn both_sizes_render_as_ghost_icon_buttons_in_composer_send_actions() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatComposer {
                on_submit: |_| {},
                send_actions: rsx! {
                    ChatDictationButton {
                        dictation: ChatDictationState::Idle,
                        on_toggle: |_| {},
                    }
                    ChatDictationButton {
                        dictation: ChatDictationState::Idle,
                        size: ChatDictationButtonSize::Small,
                        on_toggle: |_| {},
                    }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let actions = html
        .split_once("astryx-chat-composer__send-actions")
        .expect("composer send actions")
        .1;
    assert_eq!(actions.matches("astryx-chat-dictation-button ").count(), 2);
    for (control, size) in actions
        .split("astryx-chat-dictation-button ")
        .skip(1)
        .zip(["md", "sm"])
    {
        let control = control.split_once("</button>").expect("toggle button").0;
        // Each size appears on both the wrapper and the delegated Button.
        assert_eq!(control.matches(&format!("data-size=\"{size}\"")).count(), 2);
        assert!(control.contains("data-variant=\"ghost\""));
        assert!(control.contains("aria-label=\"Start dictation\""));
        assert!(control.contains("<svg"));
    }
    assert!(!actions.contains("astryx-chat-dictation-button__meter"));
}

#[test]
fn label_override_is_stable_while_listening_and_when_unsupported() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatDictationButton {
                dictation: ChatDictationState::Listening { bands: [0.0; 5], volume: 0.0 },
                label: "Voice input",
                on_toggle: |_| {},
            }
            ChatDictationButton {
                dictation: ChatDictationState::Unsupported,
                is_hidden_when_unsupported: false,
                label: "Voice input",
                on_toggle: |_| {},
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("aria-label=\"Voice input\"").count(), 2);
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 1);
    assert_eq!(html.matches("astryx-chat-dictation-button__bar").count(), 5);
    assert!(!html.contains("Start dictation") && !html.contains("Stop dictation"));
}

#[test]
fn hook_return_starts_unsupported_during_ssr_and_keeps_composer_available() {
    let mut dom = VirtualDom::new(|| {
        let dictation = use_metered_chat_dictation(ChatDictationOptions::default());
        assert!(matches!(dictation.state, ChatDictationState::Unsupported));
        assert!(!dictation.is_speaking);
        assert!(dictation.interim_transcript.is_empty());
        rsx! {
            ChatComposer {
                on_submit: |_| {},
                placeholder: "Type without speech support",
                send_actions: rsx! {
                    ChatDictationButton {
                        dictation: dictation.state,
                        on_toggle: dictation.toggle,
                    }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("<textarea"));
    assert!(html.contains("placeholder=\"Type without speech support\""));
    assert!(html.contains("aria-label=\"Send\""));
    assert!(!html.contains("astryx-chat-dictation-button"));
}
