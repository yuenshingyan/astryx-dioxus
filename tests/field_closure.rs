use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Field, FieldStatusInput, FieldStatusPlacement, InputStatusType, TextInput};

#[test]
fn native_and_group_fields_preserve_caller_owned_description_wiring() {
    for is_group_label in [false, true] {
        for has_explicit_ids in [false, true] {
            let description_id = has_explicit_ids.then(|| String::from("caller-help"));
            let message_id = has_explicit_ids.then(|| String::from("caller-feedback"));
            let expected_description = description_id.as_deref().unwrap_or("custom-desc");
            let expected_message = message_id.as_deref().unwrap_or("custom-status");
            let references = format!("{expected_description} {expected_message}");
            let child = if is_group_label {
                rsx! {
                    div { id: "custom", role: "group", "aria-labelledby": "caller-label",
                        "aria-describedby": references.clone(),
                        input { id: "member", r#type: "checkbox", checked: true }
                    }
                }
            } else {
                rsx! {
                    input { id: "custom", "aria-describedby": references.clone(),
                        value: "Caller value", "aria-invalid": "false"
                    }
                }
            };
            let html = render_element(rsx! {
                Field { label: "Caller label", input_id: "custom", label_id: "caller-label",
                    is_group_label, description: "Caller description", description_id: description_id.clone(),
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("Caller feedback".into()), message_id: message_id.clone() },
                    {child}
                }
            });
            for id in [
                "custom",
                "caller-label",
                expected_description,
                expected_message,
            ] {
                assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1, "{html}");
            }
            assert!(
                html.contains(&format!("aria-describedby=\"{references}\"")),
                "{html}"
            );
            let label_tag = if is_group_label { "span" } else { "label" };
            assert!(
                html.contains(&format!("<{label_tag} class=\"astryx-field-label ")),
                "{html}"
            );
            assert_eq!(html.contains("for=\"custom\""), !is_group_label, "{html}");
            if is_group_label {
                assert!(html.contains("aria-labelledby=\"caller-label\""), "{html}");
                assert!(html.contains("checked"), "{html}");
            } else {
                assert!(html.contains("value=\"Caller value\""), "{html}");
                assert!(html.contains("aria-invalid=\"false\""), "{html}");
            }
            if has_explicit_ids {
                assert!(!html.contains("id=\"custom-desc\""), "{html}");
                assert!(!html.contains("id=\"custom-status\""), "{html}");
            }
        }
    }
}

#[test]
fn caller_artwork_precedes_label_and_help_is_an_external_named_button() {
    let html = render_element(rsx! {
        Field { label: "Digest", input_id: "digest", label_tooltip: "Weekly news",
            label_icon: rsx! { span { "data-caller-artwork": "true", "aria-hidden": "true", "*" } },
            input { id: "digest", r#type: "checkbox" }
        }
    });
    let (label, remainder) = html.split_once("</label>").expect("native label");
    assert!(
        label.find("data-caller-artwork") < label.find("Digest"),
        "{html}"
    );
    assert!(label.contains("aria-hidden=\"true\""), "{html}");
    assert!(!label.contains("<button"), "{html}");
    let (help, _) = remainder.split_once("<input").expect("caller control");
    assert!(help.contains("<button"), "{html}");
    assert!(help.contains("type=\"button\""), "{html}");
    assert!(help.contains("aria-label=\"About Digest\""), "{html}");
}

#[test]
fn width_belongs_to_field_root_and_standalone_text_input_has_one_shell() {
    for status_variant in [
        FieldStatusPlacement::Attached,
        FieldStatusPlacement::Detached,
    ] {
        let html = render_element(rsx! {
            Field { label: "Sized", input_id: "sized", width: Some("75%".into()), status_variant,
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Feedback".into()), message_id: None },
                input { id: "sized" }
            }
        });
        let root = html.split('>').next().expect("Field root");
        assert!(root.contains("class=\"astryx-field "), "{html}");
        assert!(root.contains("width:75%"), "{html}");
        assert_eq!(html.matches("width:75%").count(), 1, "{html}");
    }
    let html = render_element(rsx! {
        TextInput { id: "standalone", label: "Standalone", value: "Caller value" }
    });
    assert_eq!(html.matches("class=\"astryx-field ").count(), 1, "{html}");
    assert_eq!(html.matches("for=\"standalone\"").count(), 1, "{html}");
    assert_eq!(html.matches("id=\"standalone\"").count(), 1, "{html}");
}

#[test]
fn field_label_defaults_equal_explicit_false_flags() {
    let defaults = render_element(rsx! {
        Field { label: "Search", input_id: "search", input { id: "search" } }
    });
    let explicit = render_element(rsx! {
        Field { label: "Search", input_id: "search",
            is_group_label: false, is_label_hidden: false, is_disabled: false,
            is_optional: false, is_required: false,
            input { id: "search" }
        }
    });
    assert_eq!(defaults, explicit);
    assert!(
        defaults.contains("for=\"search\">Search</label>"),
        "{defaults}"
    );
    for absent in [
        "data-label-hidden",
        "data-disabled",
        "astryx-field-label__marker",
        "data-type=",
    ] {
        assert!(!defaults.contains(absent), "{absent}: {defaults}");
    }
}

#[test]
fn field_forwards_every_group_hidden_disabled_combination_to_its_label() {
    for is_group_label in [false, true] {
        for is_label_hidden in [false, true] {
            for is_disabled in [false, true] {
                let html = render_element(rsx! {
                    Field { label: "Preferences", input_id: "preferences", label_id: "preferences-name",
                        is_group_label, is_label_hidden, is_disabled,
                        input { id: "preferences" }
                    }
                });
                let label = html
                    .split('<')
                    .find(|tag| tag.contains("class=\"astryx-field-label "))
                    .expect("FieldLabel root");
                assert_eq!(label.starts_with("span "), is_group_label, "{html}");
                assert_eq!(label.starts_with("label "), !is_group_label, "{html}");
                assert_eq!(
                    label.contains("for=\"preferences\""),
                    !is_group_label,
                    "{html}"
                );
                assert!(label.contains("id=\"preferences-name\""), "{html}");
                assert_eq!(
                    label.contains("data-label-hidden=\"true\""),
                    is_label_hidden,
                    "{html}"
                );
                assert_eq!(
                    label.contains("data-disabled=\"true\""),
                    is_disabled,
                    "{html}"
                );
                assert!(label.ends_with(">Preferences"), "{html}");
                assert!(!html.contains("aria-hidden"), "{html}");
                let control = html.split_once("<input").expect("caller control").1;
                assert!(
                    !control.contains("disabled"),
                    "Field must not alter its child: {html}"
                );
            }
        }
    }
}

#[test]
fn field_optionality_matrix_renders_at_most_one_marker() {
    for (is_optional, is_required, expected) in [
        (false, false, None),
        (true, false, Some("Optional")),
        (false, true, Some("Required")),
        (true, true, Some("Optional")),
    ] {
        let html = render_element(rsx! {
            Field { label: "Name", input_id: "name", is_optional, is_required,
                input { id: "name" }
            }
        });
        assert_eq!(
            html.matches("astryx-field-label__marker").count(),
            usize::from(expected.is_some()),
            "{html}"
        );
        for marker in ["Optional", "Required"] {
            assert_eq!(
                html.contains(&format!("{marker}</span>")),
                expected == Some(marker),
                "{html}"
            );
        }
        assert_eq!(
            html.contains("data-field-diagnostic="),
            cfg!(debug_assertions) && is_optional && is_required,
            "{html}"
        );
        let control = html.split_once("<input").expect("caller control").1;
        assert!(!control.contains("required"), "{html}");
    }
}

#[test]
fn every_severity_and_inline_placement_handles_optional_message_and_id() {
    assert!(FieldStatusPlacement::default() == FieldStatusPlacement::Attached);
    for (status_type, severity) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        for (status_variant, variant) in [
            (FieldStatusPlacement::Attached, "attached"),
            (FieldStatusPlacement::Detached, "detached"),
        ] {
            for message in [None, Some(String::new()), Some(String::from("Feedback"))] {
                for message_id in [None, Some(String::from("custom-feedback"))] {
                    let has_message = message.as_ref().is_some_and(|text| !text.is_empty());
                    let expected_id = message_id.as_deref().unwrap_or("name-status");
                    let html = render_element(rsx! {
                        Field { label: "Name", input_id: "name", status_variant,
                            status: FieldStatusInput { status_type, message: message.clone(), message_id: message_id.clone() },
                            input { id: "name" }
                        }
                    });
                    assert_eq!(
                        html.matches("data-astryx-field-status=").count(),
                        usize::from(has_message),
                        "{html}"
                    );
                    assert_eq!(
                        html.contains(&format!("id=\"{expected_id}\"")),
                        has_message,
                        "{html}"
                    );
                    if has_message {
                        let root = html
                            .split('<')
                            .find(|tag| tag.contains("data-astryx-field-status="))
                            .expect("status root");
                        assert!(
                            root.contains(&format!("data-type=\"{severity}\"")),
                            "{html}"
                        );
                        assert!(
                            root.contains(&format!("data-variant=\"{variant}\"")),
                            "{html}"
                        );
                        assert!(html.contains("Feedback"), "{html}");
                        if message_id.is_some() {
                            assert!(!html.contains("id=\"name-status\""), "{html}");
                        }
                    } else {
                        assert!(!html.contains("data-type="), "{html}");
                    }
                    assert_eq!(
                        html.contains("astryx-field__control-status"),
                        status_variant == FieldStatusPlacement::Attached,
                        "{html}"
                    );
                    assert!(
                        !html.contains("aria-invalid") && !html.contains("aria-describedby"),
                        "{html}"
                    );
                }
            }
        }
    }
}
