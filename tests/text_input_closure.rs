use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    FieldStatusInput, FieldStatusPlacement, InputStatusType, TextInput, TextInputType,
};

fn input_tag(html: &str) -> &str {
    html.split_once("<input")
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(tag, _)| tag)
        .expect("input opening tag")
}

#[test]
fn autocomplete_tokens_do_not_replace_the_controlled_value() {
    for autocomplete in [
        None,
        Some("off"),
        Some("username"),
        Some("new-password"),
        Some("one-time-code"),
        Some("email"),
        Some("tel"),
        Some("street-address"),
        Some("section-checkout shipping street-address"),
    ] {
        for value in ["", "Caller-owned value"] {
            let mut dom = VirtualDom::new_with_props(
                |(autocomplete, value)| {
                    rsx! { TextInput { label: "Account", value, autocomplete } }
                },
                (autocomplete.map(str::to_owned), value),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let control = input_tag(&html);
            assert!(control.contains(&format!("value=\"{value}\"")), "{html}");
            assert_eq!(
                control.contains(" autocomplete="),
                autocomplete.is_some(),
                "{html}"
            );
            if let Some(token) = autocomplete {
                assert!(
                    control.contains(&format!("autocomplete=\"{token}\"")),
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn optional_anatomy_keeps_label_description_and_submission_associations() {
    for is_label_hidden in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |is_label_hidden| {
                rsx! {
                    TextInput { id: "anatomy", label: "Account", value: "Saved",
                        html_name: "account", placeholder: "Enter account", is_label_hidden,
                        description: "Use your work account.", label_tooltip: "Account help.",
                        start_icon: rsx! { svg { "data-test-start-icon": "true" } },
                        has_clear: true, is_loading: true, width: Some("300px".into()),
                        status: FieldStatusInput {
                            status_type: InputStatusType::Success,
                            message: Some("Account accepted.".to_owned()), message_id: None,
                        },
                    }
                }
            },
            is_label_hidden,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = input_tag(&html);
        for fragment in [
            "id=\"anatomy\"",
            "name=\"account\"",
            "value=\"Saved\"",
            "placeholder=\"Enter account\"",
            "aria-busy=\"true\"",
            "aria-describedby=\"anatomy-desc anatomy-status\"",
        ] {
            assert!(control.contains(fragment), "{fragment}: {html}");
        }
        for fragment in [
            "for=\"anatomy\"",
            "Account",
            "id=\"anatomy-desc\"",
            "Use your work account.",
            "id=\"anatomy-status\"",
            "Account accepted.",
            "aria-label=\"About Account\"",
            "Account help.",
            "astryx-text-input__icon\" aria-hidden=\"true\"",
            "data-test-start-icon=\"true\"",
            "astryx-text-input__status-icon",
            "astryx-spinner",
            "aria-label=\"Clear Account\"",
            "style=\"width:300px;\"",
        ] {
            assert!(html.contains(fragment), "{fragment}: {html}");
        }
        assert_eq!(
            html.contains("data-label-hidden=\"true\""),
            is_label_hidden,
            "{html}"
        );
        assert!(
            !control.contains("aria-label="),
            "placeholder must not replace label: {html}"
        );
    }
}

#[test]
fn disabled_precedes_read_only_and_only_disabled_reasons_are_linked() {
    for is_disabled in [false, true] {
        for is_read_only in [false, true] {
            for has_reason in [false, true] {
                let disabled_message = has_reason.then(|| "Managed by your workspace.".to_owned());
                let mut dom = VirtualDom::new_with_props(
                    |(is_disabled, is_read_only, disabled_message)| {
                        rsx! {
                            TextInput { id: "state-matrix", label: "Reference", value: "Saved",
                                html_name: "reference", is_disabled, is_read_only, disabled_message,
                                has_clear: true }
                        }
                    },
                    (is_disabled, is_read_only, disabled_message),
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                let control = input_tag(&html);
                assert!(control.contains("value=\"Saved\""), "{html}");
                assert_eq!(
                    control.contains(" readonly"),
                    is_disabled || is_read_only,
                    "{html}"
                );
                assert_eq!(
                    control.contains("aria-disabled=\"true\""),
                    is_disabled,
                    "{html}"
                );
                assert_eq!(
                    control.contains("name=\"reference\""),
                    !is_disabled,
                    "{html}"
                );
                assert!(!control.contains(" disabled"), "{html}");
                assert!(!control.contains("tabindex=\"-1\""), "{html}");
                assert_eq!(
                    html.contains("astryx-input-clear-button"),
                    !is_disabled && !is_read_only,
                    "{html}"
                );
                assert_eq!(
                    html.contains("Managed by your workspace."),
                    is_disabled && has_reason,
                    "{html}"
                );
                assert_eq!(
                    control.contains("aria-describedby="),
                    is_disabled && has_reason,
                    "{html}"
                );
                if is_disabled && has_reason {
                    let id = control
                        .split_once("aria-describedby=\"")
                        .and_then(|(_, rest)| rest.split_once('"'))
                        .map(|(id, _)| id)
                        .expect("disabled reason association");
                    assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
                    assert!(html.contains("role=\"tooltip\""), "{html}");
                }
            }
        }
    }
}

#[test]
fn unset_keyboard_traits_preserve_browser_defaults_for_every_native_type() {
    for (input_type, kind) in [
        (TextInputType::Text, "text"),
        (TextInputType::Password, "password"),
        (TextInputType::Email, "email"),
        (TextInputType::Search, "search"),
        (TextInputType::Tel, "tel"),
        (TextInputType::Url, "url"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |input_type| rsx! { TextInput { label: "Value", value: "Saved", input_type } },
            input_type,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = input_tag(&html);
        assert!(control.contains(&format!("type=\"{kind}\"")), "{html}");
        for attribute in ["enterkeyhint=", "inputmode=", "autocapitalize="] {
            assert!(!control.contains(attribute), "{attribute}: {html}");
        }
    }
}

#[test]
fn inline_status_matrix_preserves_severity_message_and_placement() {
    for (status_type, severity) in [
        (InputStatusType::Error, "error"),
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Success, "success"),
    ] {
        for (status_variant, placement) in [
            (FieldStatusPlacement::Attached, "attached"),
            (FieldStatusPlacement::Detached, "detached"),
        ] {
            for has_message in [false, true] {
                let status = FieldStatusInput {
                    status_type,
                    message: has_message.then(|| "Check this value.".to_owned()),
                    message_id: None,
                };
                let mut dom = VirtualDom::new_with_props(
                    |(status, status_variant)| {
                        rsx! {
                            TextInput { id: "status-matrix", label: "Name", value: "Sam",
                                status, status_variant }
                        }
                    },
                    (status, status_variant),
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                let control = input_tag(&html);
                assert!(
                    html.contains(&format!("data-status=\"{severity}\"")),
                    "{html}"
                );
                assert_eq!(
                    control.contains("aria-invalid=\"true\""),
                    status_type == InputStatusType::Error,
                    "{html}"
                );
                assert_eq!(
                    control.contains("aria-describedby=\"status-matrix-status\""),
                    has_message,
                    "{html}"
                );
                assert_eq!(
                    html.contains("id=\"status-matrix-status\""),
                    has_message,
                    "{html}"
                );
                assert_eq!(html.contains("Check this value."), has_message, "{html}");
                assert_eq!(
                    html.contains(&format!("data-variant=\"{placement}\"")),
                    has_message,
                    "{html}"
                );
                assert_eq!(
                    html.contains("astryx-text-input__status-icon"),
                    status_variant == FieldStatusPlacement::Attached,
                    "{html}"
                );
                assert_eq!(
                    html.contains("astryx-field-status-icon"),
                    has_message && status_variant == FieldStatusPlacement::Detached,
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn omitted_status_placement_is_attached() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextInput { label: "Name", value: "Sam", status: FieldStatusInput {
                status_type: InputStatusType::Success,
                message: Some("Saved.".to_owned()),
                message_id: None,
            } }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-variant=\"attached\""), "{html}");
    assert!(html.contains("astryx-text-input__status-icon"), "{html}");
    assert!(!html.contains("astryx-field-status-icon"), "{html}");
}

#[test]
fn correction_and_spellcheck_are_independent_tristates() {
    for has_auto_correct in [None, Some(false), Some(true)] {
        for has_spell_check in [None, Some(false), Some(true)] {
            let mut dom = VirtualDom::new_with_props(
                |(has_auto_correct, has_spell_check)| {
                    rsx! {
                        TextInput { label: "Name", value: "Sam", has_auto_correct, has_spell_check }
                    }
                },
                (has_auto_correct, has_spell_check),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let control = input_tag(&html);
            assert_eq!(
                control.contains(" autocorrect="),
                has_auto_correct.is_some(),
                "{html}"
            );
            assert_eq!(
                control.contains(" spellcheck="),
                has_spell_check.is_some(),
                "{html}"
            );
            if let Some(enabled) = has_auto_correct {
                let value = if enabled { "on" } else { "off" };
                assert!(
                    control.contains(&format!(" autocorrect=\"{value}\"")),
                    "{html}"
                );
            }
            if let Some(enabled) = has_spell_check {
                assert!(
                    control.contains(&format!(" spellcheck=\"{enabled}\"")),
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn explicit_boolean_states_keep_label_and_native_semantics() {
    for is_enabled in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |is_enabled| {
                rsx! {
                    TextInput { id: "boolean-matrix", label: "Name", value: "Sam",
                        html_name: "name", is_label_hidden: is_enabled,
                        is_read_only: is_enabled, is_loading: is_enabled,
                        has_auto_focus: is_enabled, has_clear: false,
                        is_disabled: false, is_optional: false, is_required: false }
                }
            },
            is_enabled,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = input_tag(&html);
        assert!(html.contains("for=\"boolean-matrix\""), "{html}");
        assert!(html.contains("Name"), "{html}");
        assert!(control.contains("name=\"name\""), "{html}");
        assert_eq!(
            html.contains("data-label-hidden=\"true\""),
            is_enabled,
            "{html}"
        );
        assert_eq!(control.contains(" readonly"), is_enabled, "{html}");
        assert_eq!(control.contains(" autofocus"), is_enabled, "{html}");
        assert_eq!(control.contains("aria-busy=\"true\""), is_enabled, "{html}");
        assert_eq!(html.contains("astryx-spinner"), is_enabled, "{html}");
        assert!(!control.contains("aria-disabled"), "{html}");
        assert!(!control.contains("aria-required"), "{html}");
        assert!(!html.contains("astryx-input-clear-button"), "{html}");
        assert!(!html.contains("astryx-field-label__marker"), "{html}");
    }
}
