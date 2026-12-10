use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Field, FieldStatusInput, FieldStatusPlacement, InputStatusType};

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
