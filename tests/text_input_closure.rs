use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{FieldStatusInput, FieldStatusPlacement, InputStatusType, TextInput};

fn input_tag(html: &str) -> &str {
    html.split_once("<input")
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(tag, _)| tag)
        .expect("input opening tag")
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
