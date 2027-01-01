use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ChatComposerInput, ChatDictationButton, ChatDictationOptions, ChatDictationState, ChatLayout,
    ChatLayoutScrollRef, ChatMessageList, use_metered_chat_dictation, use_speech_recognition,
};

#[component]
fn DictationPreview() -> Element {
    let on_result = use_callback(|_: String| panic!("SSR cannot receive browser transcripts"));
    let on_error =
        use_callback(|_: String| panic!("SSR cannot receive browser recognition errors"));
    let dictation = use_metered_chat_dictation(ChatDictationOptions {
        on_result: Some(on_result),
        on_error: Some(on_error),
        has_sounds: true,
    });
    let speech = use_speech_recognition(Some("en-GB".to_owned()), move |text| on_result.call(text));

    assert!(dictation.state == ChatDictationState::Unsupported);
    assert!(!dictation.is_speaking && dictation.interim_transcript.is_empty());
    assert!(
        !speech.is_supported() && !speech.is_listening() && speech.interim_transcript().is_empty()
    );
    dictation.toggle.call(());
    speech.toggle();

    rsx! {
        ChatDictationButton {
            dictation: dictation.state,
            on_toggle: dictation.toggle,
            is_hidden_when_unsupported: false,
            start_label: "Dictate a reply",
        }
    }
}

#[test]
fn server_dictation_is_unsupported_without_invoking_caller_callbacks() {
    let html = render_element(rsx! { DictationPreview {} });
    assert!(html.contains("aria-label=\"Dictate a reply\""), "{html}");
    assert!(html.contains("aria-disabled=\"true\""), "{html}");
    assert!(
        !html.contains("astryx-chat-dictation-button__meter"),
        "{html}"
    );
}

#[component]
fn ChatPreview() -> Element {
    let load = use_callback(|()| -> Pin<Box<dyn Future<Output = ()>>> {
        panic!("SSR must not load browser-observed history");
    });
    let submit = use_callback(|_: String| panic!("SSR must not submit a draft"));
    rsx! {
        ChatLayout {
            scroll_ref: ChatLayoutScrollRef::ElementId("chat-reader".to_owned()),
            composer: rsx! {
                ChatComposerInput { label: "Reply", value: "Unsent draft", max_rows: 0, on_submit: submit }
            },
            ChatMessageList {
                scroll_to_top_action: load,
                "aria-label": "Transcript",
                is_streaming: true,
                "Latest reply"
            }
        }
    }
}

#[test]
fn server_chat_keeps_scroll_transcript_and_native_editor_semantics() {
    let html = render_element(rsx! { ChatPreview {} });
    for expected in [
        "data-scroll-external=\"true\"",
        "aria-label=\"Scroll to bottom\"",
        "role=\"log\"",
        "aria-label=\"Transcript\"",
        "aria-live=\"polite\"",
        "aria-busy=\"true\"",
        "astryx-chat-message-list__sentinel",
        "aria-label=\"Reply\"",
        " rows=1 ",
        "data-submit=\"true\"",
        "data-history=\"true\"",
        "--_composer-max-rows:1",
        "Unsent draft",
        "type=\"file\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("astryx-chat-message-list__loading"),
        "{html}"
    );
}
