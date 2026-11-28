use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{AutoCapitalize, EnterKeyHint, InputMode, TextArea};

#[test]
fn textarea_renders_initial_text_and_native_limit() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea { label: "Notes", id: "notes", value: "😀\nSecond", html_max_length: 1, is_read_only: true }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("for=\"notes\"") && html.contains("id=\"notes\""),
        "{html}"
    );
    assert!(
        html.contains("readonly") && html.contains("maxlength=1"),
        "{html}"
    );
    assert!(html.contains(">😀\nSecond</textarea>"), "{html}");
}

#[test]
fn textarea_forwards_optional_keyboard_hints_to_the_native_control() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea { id: "default", label: "Default", value: "" }
            TextArea { id: "prose", label: "Prose", value: "", has_auto_correct: true }
            TextArea {
                id: "code", label: "Code", value: "", has_auto_correct: false,
                enter_key_hint: EnterKeyHint::Done, input_mode: InputMode::Numeric,
                auto_capitalize: AutoCapitalize::Off,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let control = |id: &str| {
        let id = format!("id=\"{id}\"");
        html.split("<textarea")
            .skip(1)
            .filter_map(|markup| markup.split_once('>').map(|(attrs, _)| attrs))
            .find(|attrs| attrs.contains(&id))
            .unwrap()
    };
    for attribute in [
        "autocorrect",
        "enterkeyhint",
        "inputmode",
        "autocapitalize",
        "maxlength",
    ] {
        assert!(!control("default").contains(attribute), "{html}");
    }
    assert!(control("prose").contains("autocorrect=\"on\""), "{html}");
    for attribute in [
        "autocorrect=\"off\"",
        "enterkeyhint=\"done\"",
        "inputmode=\"numeric\"",
        "autocapitalize=\"off\"",
    ] {
        assert!(control("code").contains(attribute), "{html}");
    }
}

#[test]
fn textarea_keeps_icon_and_spinner_outside_the_native_control() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea {
                label: "Notes",
                value: "Native text",
                start_icon: rsx! { span { "Compose icon" } },
                is_loading: true,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, frame) = html.split_once("<div class=\"astryx-text-area\"").unwrap();
    let (before, control) = frame.split_once("<textarea").unwrap();
    let (control, after) = control.split_once("</textarea>").unwrap();
    assert!(
        before.contains("class=\"astryx-text-area__icon\""),
        "{html}"
    );
    assert!(control.ends_with(">Native text"), "{html}");
    assert!(
        after.starts_with("<span class=\"astryx-text-area__loading\""),
        "{html}"
    );
}
