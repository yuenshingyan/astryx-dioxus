use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AutoCapitalize, ElementSize, EnterKeyHint, FieldStatusInput, FieldStatusPlacement, InputMode,
    InputStatusType, TextArea,
};

fn control_attributes<'a>(html: &'a str, id: &str) -> &'a str {
    let id = format!(" id=\"{id}\"");
    html.split("<textarea")
        .skip(1)
        .filter_map(|markup| markup.split_once('>').map(|(attrs, _)| attrs))
        .find(|attrs| attrs.contains(&id))
        .expect("textarea with the requested ID")
}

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
    let control = |id: &str| control_attributes(&html, id);
    for attribute in [
        "autocorrect",
        "enterkeyhint",
        "inputmode",
        "autocapitalize",
        "autocomplete",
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
fn textarea_forwards_every_enter_key_label() {
    for (hint, token) in [
        (EnterKeyHint::Enter, "enter"),
        (EnterKeyHint::Done, "done"),
        (EnterKeyHint::Go, "go"),
        (EnterKeyHint::Next, "next"),
        (EnterKeyHint::Previous, "previous"),
        (EnterKeyHint::Search, "search"),
        (EnterKeyHint::Send, "send"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |hint: EnterKeyHint| {
                rsx! {
                    TextArea { id: "hint", label: "Hint", value: "First\nSecond", enter_key_hint: hint }
                }
            },
            hint,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            control_attributes(&html, "hint").contains(&format!("enterkeyhint=\"{token}\"")),
            "{html}"
        );
        assert!(html.contains(">First\nSecond</textarea>"), "{html}");
    }
}

#[test]
fn textarea_input_modes_do_not_validate_or_rewrite_controlled_text() {
    for (mode, token) in [
        (InputMode::None, "none"),
        (InputMode::Text, "text"),
        (InputMode::Tel, "tel"),
        (InputMode::Url, "url"),
        (InputMode::Email, "email"),
        (InputMode::Numeric, "numeric"),
        (InputMode::Decimal, "decimal"),
        (InputMode::Search, "search"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |mode: InputMode| {
                rsx! {
                    TextArea { id: "mode", label: "Mode", value: "letters 😀 + 1.2\nnot-an-email", input_mode: mode }
                }
            },
            mode,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = control_attributes(&html, "mode");
        assert!(
            control.contains(&format!("inputmode=\"{token}\"")),
            "{html}"
        );
        assert!(
            !control.contains("pattern=") && !control.contains("aria-invalid"),
            "{html}"
        );
        assert!(
            html.contains(">letters 😀 + 1.2\nnot-an-email</textarea>"),
            "{html}"
        );
    }
}

#[test]
fn textarea_preserves_capitalization_aliases_and_autocomplete_tokens() {
    for (capitalization, token) in [
        (AutoCapitalize::Off, "off"),
        (AutoCapitalize::None, "none"),
        (AutoCapitalize::On, "on"),
        (AutoCapitalize::Sentences, "sentences"),
        (AutoCapitalize::Words, "words"),
        (AutoCapitalize::Characters, "characters"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |capitalization: AutoCapitalize| {
                rsx! {
                    TextArea { id: "caps", label: "Capitalization", value: "lowercase. still lowercase.",
                        auto_capitalize: capitalization, autocomplete: "section-notes shipping street-address",
                    }
                }
            },
            capitalization,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = control_attributes(&html, "caps");
        assert!(
            control.contains(&format!("autocapitalize=\"{token}\"")),
            "{html}"
        );
        assert!(
            control.contains("autocomplete=\"section-notes shipping street-address\""),
            "{html}"
        );
        assert!(
            html.contains(">lowercase. still lowercase.</textarea>"),
            "{html}"
        );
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

#[test]
fn size_is_independent_of_rows_and_optional_takes_precedence() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea { id: "auto", label: "Title", value: "", has_auto_focus: true, is_required: true }
            TextArea { id: "short", label: "Reply", value: "", size: ElementSize::Small,
                rows: 2, is_optional: true, is_required: true, is_label_hidden: true,
            }
            TextArea { id: "tall", label: "Notes", value: "", size: ElementSize::Large }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, size, rows) in [("auto", "md", 3), ("short", "sm", 2), ("tall", "lg", 3)] {
        let frame = format!("class=\"astryx-text-area\" data-size=\"{size}\"");
        assert!(html.contains(&frame), "{html}");
        assert!(
            control_attributes(&html, id).contains(&format!("rows={rows}")),
            "{html}"
        );
    }
    let required = control_attributes(&html, "auto");
    assert!(
        required.contains("aria-required=\"true\"") && required.contains(" autofocus"),
        "{html}"
    );
    let optional = control_attributes(&html, "short");
    assert!(
        !optional.contains("aria-required") && !optional.contains("autofocus"),
        "{html}"
    );
    assert!(
        html.contains("for=\"short\"")
            && html.contains("Optional")
            && !html.contains("data-field-diagnostic"),
        "{html}"
    );
}

#[test]
fn only_disabled_textarea_links_the_reason_and_loses_its_name() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea { id: "read-only", label: "Reference", value: "Read me", html_name: "reference",
                is_read_only: true, disabled_message: "Ignored reason",
            }
            TextArea { id: "disabled", label: "Locked", value: "Keep visible", html_name: "locked",
                is_disabled: true, is_read_only: true, description: "Help text", disabled_message: "Editing locked",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let read_only = control_attributes(&html, "read-only");
    assert!(
        read_only.contains("readonly") && read_only.contains("name=\"reference\""),
        "{html}"
    );
    assert!(
        !read_only.contains("aria-disabled") && !html.contains("Ignored reason"),
        "{html}"
    );
    let disabled = control_attributes(&html, "disabled");
    assert!(
        disabled.contains("readonly") && disabled.contains("aria-disabled=\"true\""),
        "{html}"
    );
    assert!(
        !disabled.contains(" name=") && !disabled.contains(" disabled"),
        "{html}"
    );
    let reason_id = disabled
        .split_once("aria-describedby=\"disabled-desc ")
        .and_then(|(_, tail)| tail.split_once('"'))
        .expect("linked reason")
        .0;
    assert!(
        html.contains(&format!("id=\"{reason_id}\"")) && html.contains("Editing locked"),
        "{html}"
    );
}

#[test]
fn attached_status_shows_glyph_without_message_and_detached_delegates_its_glyph() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea { id: "attached", label: "Notes", value: "",
                status: FieldStatusInput { status_type: InputStatusType::Error, message: None, message_id: None },
            }
            TextArea { id: "detached", label: "Summary", value: "",
                status_variant: FieldStatusPlacement::Detached,
                status: FieldStatusInput { status_type: InputStatusType::Warning, message: Some("Add some detail".into()), message_id: Some("summary-warning".into()) },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let attached = control_attributes(&html, "attached");
    assert!(
        attached.contains("aria-invalid=\"true\"") && !attached.contains("aria-describedby"),
        "{html}"
    );
    assert_eq!(
        html.matches("astryx-text-area__status-icon").count(),
        1,
        "{html}"
    );
    assert_eq!(
        html.matches("astryx-field-status-icon").count(),
        1,
        "{html}"
    );
    let detached = control_attributes(&html, "detached");
    assert!(
        detached.contains("aria-describedby=\"summary-warning\"")
            && !detached.contains("aria-invalid"),
        "{html}"
    );
    assert!(
        html.contains("id=\"summary-warning\"") && html.contains("Add some detail"),
        "{html}"
    );
}
