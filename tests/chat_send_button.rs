use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ChatComposer, ChatSendButton, ChatSendButtonSize, IconEntry, InternationalizationProvider,
    MessagesByLocale, register_icons,
};

#[test]
fn missing_readiness_defaults_to_disabled_send() {
    let mut dom = VirtualDom::new(|| rsx! { ChatSendButton {} });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "<button",
        "type=\"button\"",
        "aria-disabled=\"true\"",
        "aria-label=\"Send\"",
        "data-variant=\"primary\"",
        "data-size=\"md\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn composer_default_action_inherits_readiness_and_streaming_state() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatComposer { value: "  ".to_owned(), on_submit: |_| {} }
            ChatComposer { value: "Hello".to_owned(), on_submit: |_| {} }
            ChatComposer { is_stop_shown: true, on_submit: |_| {}, on_stop: |_| {} }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let actions = html
        .split("<button ")
        .skip(1)
        .filter_map(|markup| markup.split_once('>').map(|(attrs, _)| attrs))
        .filter(|attrs| attrs.contains("astryx-chat-send-button"))
        .collect::<Vec<_>>();
    assert_eq!(actions.len(), 3, "{html}");
    for (attrs, label, variant, is_disabled) in [
        (actions[0], "Send", "primary", true),
        (actions[1], "Send", "primary", false),
        (actions[2], "Stop", "secondary", false),
    ] {
        assert!(
            attrs.contains(&format!("aria-label=\"{label}\"")),
            "{attrs}"
        );
        assert!(
            attrs.contains(&format!("data-variant=\"{variant}\"")),
            "{attrs}"
        );
        assert_eq!(
            attrs.contains("aria-disabled=\"true\""),
            is_disabled,
            "{attrs}"
        );
    }
}

#[test]
fn selected_state_uses_the_registry_unless_artwork_is_supplied() {
    let entries = [("arrowUp", "registered-arrow"), ("stop", "registered-stop")];
    register_icons(entries.map(|(name, marker)| {
        (
            name.to_owned(),
            IconEntry::Renderer(Rc::new(move |request| {
                rsx! { svg { "data-artwork": "{marker}-{request.size.as_str()}" } }
            })),
        )
    }))
    .expect("valid icon names");

    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatSendButton {}
            ChatSendButton { is_stop_shown: true }
            ChatSendButton { send_icon: rsx! { span { "custom-arrow" } } }
            ChatSendButton { is_stop_shown: true, stop_icon: rsx! { span { "custom-stop" } } }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let buttons = html.split("<button ").skip(1).collect::<Vec<_>>();
    assert_eq!(buttons.len(), 4, "{html}");
    for (button, artwork) in buttons.iter().zip([
        "registered-arrow-sm",
        "registered-stop-sm",
        "custom-arrow",
        "custom-stop",
    ]) {
        assert!(button.contains(artwork), "{button}");
    }
    assert_eq!(html.matches("registered-arrow").count(), 1, "{html}");
    assert_eq!(html.matches("registered-stop").count(), 1, "{html}");
}

#[test]
fn stop_ignores_send_readiness_and_uses_selected_icon() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatSendButton { is_disabled: true, is_stop_shown: true, size: ChatSendButtonSize::Small,
                stop_label: "Halt", id: "stop", send_icon: rsx! { "Wrong icon" }, stop_icon: rsx! { "Correct icon" },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "id=\"stop\"",
        "aria-label=\"Halt\"",
        "data-variant=\"secondary\"",
        "data-size=\"sm\"",
        "Correct icon",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("aria-disabled") && !html.contains("Wrong icon"),
        "{html}"
    );
}

#[test]
fn accessible_names_follow_the_selected_state_and_preserve_explicit_labels() {
    let mut dom = VirtualDom::new(|| {
        let messages = MessagesByLocale::from([(
            "fr".into(),
            [
                ("@astryx.chatSendButton.send".into(), "Envoyer".into()),
                ("@astryx.chatSendButton.stop".into(), "Arrêter".into()),
            ]
            .into(),
        )]);
        rsx! {
            InternationalizationProvider { locale: "fr", messages,
                ChatSendButton { id: "send", is_disabled: false }
                ChatSendButton { id: "stop", is_stop_shown: true }
                ChatSendButton { id: "custom", send_label: "Send" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, name) in [("send", "Envoyer"), ("stop", "Arrêter"), ("custom", "Send")] {
        let button = html
            .split("<button ")
            .filter_map(|markup| markup.split_once('>').map(|(attrs, _)| attrs))
            .find(|attrs| attrs.contains(&format!("id=\"{id}\"")))
            .unwrap_or_else(|| panic!("missing button {id}: {html}"));
        assert!(
            button.contains(&format!("aria-label=\"{name}\"")),
            "{button}"
        );
    }
}

#[test]
fn blank_names_fall_back_to_english() {
    let mut dom = VirtualDom::new(|| {
        let messages = MessagesByLocale::from([(
            "fr".into(),
            [("@astryx.chatSendButton.stop".into(), " ".into())].into(),
        )]);
        rsx! {
            InternationalizationProvider { locale: "fr", messages,
                ChatSendButton { is_stop_shown: true, stop_label: " " }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Stop\""), "{html}");
}
