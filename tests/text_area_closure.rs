use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{FieldStatusInput, FieldStatusPlacement, InputStatusType, TextArea};

fn control_attributes(html: &str) -> &str {
    html.split_once("<textarea")
        .and_then(|(_, tail)| tail.split_once('>'))
        .expect("native textarea")
        .0
}

#[test]
fn all_status_severities_link_only_nonempty_messages_in_both_supported_placements() {
    for (severity, token) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        for placement in [
            FieldStatusPlacement::Attached,
            FieldStatusPlacement::Detached,
        ] {
            for message in [None, Some(String::new()), Some("Status detail".to_owned())] {
                let has_message = message.as_ref().is_some_and(|text| !text.is_empty());
                let mut dom = VirtualDom::new_with_props(
                    |(severity, placement, message): (
                        InputStatusType,
                        FieldStatusPlacement,
                        Option<String>,
                    )| {
                        rsx! {
                            TextArea {
                                id: "status-case", label: "Notes", value: "",
                                status_variant: placement,
                                status: FieldStatusInput {
                                    status_type: severity, message, message_id: None,
                                },
                            }
                        }
                    },
                    (severity, placement, message),
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                let control = control_attributes(&html);
                assert!(html.contains(&format!("data-status=\"{token}\"")), "{html}");
                assert_eq!(
                    control.contains("aria-invalid=\"true\""),
                    severity == InputStatusType::Error,
                    "{html}"
                );
                assert_eq!(
                    control.contains("aria-describedby=\"status-case-status\""),
                    has_message,
                    "{html}"
                );
                assert_eq!(
                    html.contains("id=\"status-case-status\""),
                    has_message,
                    "{html}"
                );
                assert_eq!(html.contains("Status detail"), has_message, "{html}");
                assert_eq!(
                    html.contains("astryx-text-area__status-icon"),
                    placement == FieldStatusPlacement::Attached,
                    "{html}"
                );
                assert_eq!(
                    html.contains("astryx-field-status-icon"),
                    placement == FieldStatusPlacement::Detached && has_message,
                    "{html}"
                );
                if has_message {
                    let variant = match placement {
                        FieldStatusPlacement::Attached => "attached",
                        FieldStatusPlacement::Detached => "detached",
                    };
                    assert!(
                        html.contains(&format!("data-variant=\"{variant}\"")),
                        "{html}"
                    );
                }
            }
        }
    }
}

#[test]
fn boolean_defaults_leave_the_textarea_editable_and_spellchecked() {
    let mut dom = VirtualDom::new(|| {
        rsx! { TextArea { id: "defaults", label: "Notes", value: "Controlled text", html_name: "notes" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let control = control_attributes(&html);
    assert!(control.contains("spellcheck=\"true\""), "{html}");
    assert!(control.contains("name=\"notes\""), "{html}");
    for absent in [
        "readonly",
        "disabled",
        "autofocus",
        "autocorrect",
        "aria-required",
        "aria-busy",
    ] {
        assert!(!control.contains(absent), "unexpected {absent}: {html}");
    }
    assert!(!html.contains("astryx-text-area__loading"), "{html}");
    assert!(!html.contains("Optional"), "{html}");
    assert!(!html.contains("data-label-hidden"), "{html}");
    assert!(html.contains(">Controlled text</textarea>"), "{html}");
}

#[test]
fn hidden_optional_label_preserves_the_native_label_and_suppresses_required() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea { id: "hidden-notes", label: "Hidden notes", value: "",
                is_label_hidden: true, is_optional: true, is_required: true,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-label-hidden=\"true\""), "{html}");
    assert!(html.contains("for=\"hidden-notes\""), "{html}");
    assert!(
        html.contains("Hidden notes") && html.contains("Optional"),
        "{html}"
    );
    assert!(
        !control_attributes(&html).contains("aria-required"),
        "{html}"
    );
    assert!(!html.contains("data-field-diagnostic"), "{html}");
}

#[test]
fn loading_does_not_disable_editing_and_explicit_spellcheck_false_is_forwarded() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TextArea { label: "Busy notes", value: "Still editable", is_loading: true,
                has_spell_check: false, has_auto_focus: true,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let control = control_attributes(&html);
    assert!(control.contains("aria-busy=\"true\""), "{html}");
    assert!(control.contains("spellcheck=\"false\""), "{html}");
    assert!(control.contains(" autofocus"), "{html}");
    assert!(
        !control.contains("readonly") && !control.contains("disabled"),
        "{html}"
    );
    assert!(html.contains("astryx-text-area__loading"), "{html}");
}
