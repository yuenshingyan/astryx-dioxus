use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/chat_composer_input.rs"]
mod showcase;

#[test]
fn dictation_showcase_starts_unsupported_with_disabled_start_control() {
    let mut dom = VirtualDom::new(showcase::ChatComposerInputExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let voice = html
        .split("id=\"chat-composer-input-dictation\"")
        .nth(1)
        .expect("dictation example")
        .split("</section>")
        .next()
        .expect("dictation section");

    assert!(voice.contains("useChatDictation — Voice input"));
    assert!(voice.contains("role=\"status\""));
    assert!(voice.contains("This browser has no speech recognition"));
    assert!(voice.contains("aria-label=\"Message\""));
    let start_button = voice
        .split("<button")
        .nth(1)
        .expect("dictation start button")
        .split("</button>")
        .next()
        .expect("button content");
    // Ordinary Button labels provide their accessible name through visible text.
    assert!(start_button.contains("class=\"astryx-button__label\">Start</span>"));
    assert!(start_button.contains("aria-disabled=\"true\""));
    assert_eq!(voice.matches("<textarea").count(), 1);
    assert_eq!(voice.matches("<button").count(), 1);
}

#[test]
fn named_showcase_renders_composer_shell_placeholder_and_disabled_empty_send() {
    let mut dom = VirtualDom::new(showcase::ChatComposerInputExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let named_showcase = html.split("</section>").next().expect("showcase section");

    for expected in [
        "id=\"chat-composer-input-examples\"",
        "Chat Composer Input",
        "inline-size:450px;max-inline-size:100%",
        "class=\"astryx-chat-composer\"",
        "class=\"astryx-chat-composer__body\"",
        "class=\"astryx-chat-composer-input\"",
        "placeholder=\"Ask me anything about Astryx...\"",
        "aria-label=\"Message\"",
        "astryx-chat-send-button",
        "aria-label=\"Send\"",
        "aria-disabled=\"true\"",
    ] {
        assert!(
            named_showcase.contains(expected),
            "named showcase missing {expected}: {named_showcase}"
        );
    }
    assert_eq!(named_showcase.matches("<textarea").count(), 1);
    assert_eq!(named_showcase.matches("<button").count(), 1);
}
