use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AutoCapitalize, ElementSize, EnterKeyHint, FieldStatusInput, FieldStatusPlacement, InputMode,
    InputStatusType, InternationalizationProvider, MessagesByLocale, TextInput, TextInputType,
};

#[test]
fn defaults_omit_native_keyboard_hints_and_opt_in_states() {
    let mut dom = VirtualDom::new(|| rsx! { TextInput { label: "Display name", value: "Sam" } });
    dom.rebuild_in_place();
    let html = render(&dom);
    let control = input_tag(&html);
    assert!(control.contains("type=\"text\""), "{html}");
    assert!(html.contains("data-size=\"md\""), "{html}");
    for attr in [
        "enterkeyhint",
        "inputmode",
        "autocapitalize",
        "autocorrect",
        "spellcheck",
        "autofocus",
        "readonly",
        "aria-required",
        "aria-disabled",
        "aria-busy",
        "aria-invalid",
    ] {
        assert!(!control.contains(attr), "{attr}: {html}");
    }
    for marker in [
        "data-label-hidden",
        "astryx-field-label__marker",
        "astryx-spinner",
        "astryx-input-clear-button",
    ] {
        assert!(!html.contains(marker), "{marker}: {html}");
    }
}

#[test]
fn emits_all_native_types_sizes_and_text_entry_traits() {
    let types = [
        (TextInputType::Text, "text"),
        (TextInputType::Password, "password"),
        (TextInputType::Email, "email"),
        (TextInputType::Search, "search"),
        (TextInputType::Tel, "tel"),
        (TextInputType::Url, "url"),
    ];
    let sizes = [
        (ElementSize::Small, "sm"),
        (ElementSize::Medium, "md"),
        (ElementSize::Large, "lg"),
    ];
    let hints = [
        (EnterKeyHint::Enter, "enter"),
        (EnterKeyHint::Done, "done"),
        (EnterKeyHint::Go, "go"),
        (EnterKeyHint::Next, "next"),
        (EnterKeyHint::Previous, "previous"),
        (EnterKeyHint::Search, "search"),
        (EnterKeyHint::Send, "send"),
    ];
    let modes = [
        (InputMode::None, "none"),
        (InputMode::Text, "text"),
        (InputMode::Tel, "tel"),
        (InputMode::Url, "url"),
        (InputMode::Email, "email"),
        (InputMode::Numeric, "numeric"),
        (InputMode::Decimal, "decimal"),
        (InputMode::Search, "search"),
    ];
    let capitals = [
        (AutoCapitalize::Off, "off"),
        (AutoCapitalize::None, "none"),
        (AutoCapitalize::On, "on"),
        (AutoCapitalize::Sentences, "sentences"),
        (AutoCapitalize::Words, "words"),
        (AutoCapitalize::Characters, "characters"),
    ];
    for (index, (input_mode, mode)) in modes.into_iter().enumerate() {
        let (input_type, kind) = types[index % types.len()];
        let (size, size_value) = sizes[index % sizes.len()];
        let (enter_key_hint, hint) = hints[index % hints.len()];
        let (auto_capitalize, capitalization) = capitals[index % capitals.len()];
        let does_check = index % 2 == 0;
        let mut dom = VirtualDom::new_with_props(
            |(input_type, size, enter_key_hint, input_mode, auto_capitalize, does_check)| {
                rsx! {
                    TextInput { label: "Contact", value: "Sam", input_type, size, enter_key_hint, input_mode,
                        auto_capitalize, has_auto_correct: does_check, has_spell_check: does_check,
                        autocomplete: "section-contact name", has_auto_focus: true }
                }
            },
            (
                input_type,
                size,
                enter_key_hint,
                input_mode,
                auto_capitalize,
                does_check,
            ),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = input_tag(&html);
        let correction = if does_check { "on" } else { "off" };
        for (attr, value) in [
            ("type", kind),
            ("enterkeyhint", hint),
            ("inputmode", mode),
            ("autocapitalize", capitalization),
            ("autocorrect", correction),
            ("spellcheck", if does_check { "true" } else { "false" }),
            ("autocomplete", "section-contact name"),
            ("value", "Sam"),
        ] {
            assert!(control.contains(&format!(" {attr}=\"{value}\"")), "{html}");
        }
        // Keyboard hints must not introduce a separate validation mode.
        for attribute in [" pattern=", " min=", " max=", " step=", " required"] {
            assert!(!control.contains(attribute), "{attribute}: {html}");
        }
        assert!(control.contains(" autofocus"), "{html}");
        assert!(
            html.contains(&format!("data-size=\"{size_value}\"")),
            "{html}"
        );
    }
}

fn input_tag(html: &str) -> &str {
    html.split_once("<input")
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(tag, _)| tag)
        .expect("input opening tag")
}

#[test]
fn disabled_search_keeps_a_label_but_has_no_form_name() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextInput { id: "query", label: "Search", value: "Example", input_type: TextInputType::Search,
                is_label_hidden: true, description: "Search the catalog.", html_name: "query", is_disabled: true }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "for=\"query\"",
        "type=\"search\"",
        "readonly",
        "aria-disabled=\"true\"",
        "aria-describedby=\"query-desc\"",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
    assert!(!html.contains("name=\"query\""), "{html}");
}

#[test]
fn clear_is_opt_in_editable_and_contextually_localized() {
    for (value, has_clear, is_disabled, is_read_only, should_show_clear) in [
        ("Roadmap", true, false, false, true),
        ("", true, false, false, false),
        ("Roadmap", false, false, false, false),
        ("Roadmap", true, true, false, false),
        ("Roadmap", true, false, true, false),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(value, has_clear, is_disabled, is_read_only)| {
                let messages: MessagesByLocale = [(
                    "fr".into(),
                    [
                        (
                            "@astryx.textInput.clearLabel".into(),
                            "{label} : effacer".into(),
                        ),
                        ("@astryx.inputClearButton.tooltip".into(), "Effacer".into()),
                    ]
                    .into(),
                )]
                .into();
                rsx! {
                    InternationalizationProvider { locale: "fr", messages,
                        TextInput { label: "Projets", value, has_clear, is_disabled, is_read_only }
                    }
                }
            },
            (value, has_clear, is_disabled, is_read_only),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(
            html.contains("astryx-input-clear-button"),
            should_show_clear,
            "{html}"
        );
        if should_show_clear {
            assert!(html.contains("aria-label=\"Projets : effacer\""), "{html}");
            assert!(html.contains(">Effacer</div>"), "{html}");
        }
    }
}

#[test]
fn required_and_optional_are_semantic_not_native_validation() {
    for (is_required, is_optional, marker) in [
        (true, false, "Required"),
        (false, true, "Optional"),
        (true, true, "Optional"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(is_required, is_optional)| rsx! { TextInput { label: "Name", value: "", is_required, is_optional } },
            (is_required, is_optional),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = input_tag(&html);
        assert_eq!(
            control.contains("aria-required=\"true\""),
            !is_optional,
            "{html}"
        );
        assert!(!control.contains(" required"), "{html}");
        assert_eq!(
            html.matches("astryx-field-label__marker").count(),
            1,
            "{html}"
        );
        assert!(html.contains(&format!("</span>{marker}</span>")), "{html}");
    }
}

#[test]
fn status_glyph_follows_status_placement() {
    let glyph = "astryx-text-input__status-icon";
    for (placement, severity, message) in [
        (FieldStatusPlacement::Attached, None, None),
        (
            FieldStatusPlacement::Attached,
            Some(InputStatusType::Warning),
            None,
        ),
        (
            FieldStatusPlacement::Attached,
            Some(InputStatusType::Error),
            Some("Display name is taken."),
        ),
        (
            FieldStatusPlacement::Detached,
            Some(InputStatusType::Error),
            Some("Display name is taken."),
        ),
    ] {
        let status = severity.map(|status_type| FieldStatusInput {
            status_type,
            message: message.map(str::to_owned),
            message_id: None,
        });
        let mut dom = VirtualDom::new_with_props(
            |(status, status_variant)| {
                rsx! {
                    TextInput { id: "name", label: "Display name", value: "Sam", status, status_variant,
                        has_clear: true, is_loading: true }
                }
            },
            (status, placement),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let has_control_glyph = placement == FieldStatusPlacement::Attached && severity.is_some();
        assert_eq!(html.contains(glyph), has_control_glyph, "{html}");
        if has_control_glyph {
            let (before, after) = html.split_once(glyph).expect("trailing status glyph");
            assert!(before.contains("astryx-input-clear-button"), "{html}");
            let (attributes, _) = after.split_once('>').expect("glyph opening tag");
            assert!(attributes.contains("aria-hidden=\"true\""), "{html}");
        }
        assert_eq!(
            html.contains("astryx-field-status-icon"),
            placement == FieldStatusPlacement::Detached,
            "{html}"
        );
        assert_eq!(
            html.contains("aria-invalid=\"true\""),
            severity == Some(InputStatusType::Error),
            "{html}"
        );
        if let Some(message) = message {
            assert!(html.contains("aria-describedby=\"name-status\""), "{html}");
            assert!(html.contains("id=\"name-status\""), "{html}");
            assert!(html.contains(message), "{html}");
        }
    }
}

#[test]
fn tooltip_status_links_description_only_when_it_has_a_message() {
    for (status_type, name) in [
        (InputStatusType::Error, "Error"),
        (InputStatusType::Warning, "Warning"),
        (InputStatusType::Success, "Success"),
    ] {
        for message in [None, Some("Check this value.")] {
            let status = FieldStatusInput {
                status_type,
                message: message.map(str::to_owned),
                message_id: None,
            };
            let mut dom = VirtualDom::new_with_props(
                |status| rsx! { TextInput { label: "Project", value: "Sam", status, has_status_tooltip: true } },
                status,
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let control = input_tag(&html);
            assert_eq!(
                control.contains("aria-invalid=\"true\""),
                status_type == InputStatusType::Error,
                "{html}"
            );
            assert!(html.contains("astryx-text-input__status-icon"), "{html}");
            assert!(!html.contains("astryx-field-status\""), "{html}");
            assert_eq!(
                html.contains("astryx-text-input__status-button"),
                message.is_some(),
                "{html}"
            );
            if let Some(message) = message {
                let id = control
                    .split_once("aria-describedby=\"")
                    .and_then(|(_, rest)| rest.split_once('"'))
                    .map(|(id, _)| id)
                    .expect("tooltip description");
                assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
                assert!(html.contains(&format!("aria-label=\"{name}\"")), "{html}");
                assert!(html.contains(message), "{html}");
            } else {
                assert!(!control.contains("aria-describedby"), "{html}");
            }
        }
    }
}
