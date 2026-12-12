use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    CheckboxIndicatorState, CheckboxList, CheckboxListItem, FieldStatusInput, InputStatusType,
};

#[test]
fn every_status_supports_optional_messages_and_only_error_invalidates_items() {
    for (status_type, expected_type) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        for message in [None, Some(String::new()), Some("Status detail".to_owned())] {
            let has_message = message.as_ref().is_some_and(|text| !text.is_empty());
            let html = render_element(rsx! {
                CheckboxList { label: "Channels", status: FieldStatusInput {
                    status_type, message, message_id: Some("channel-status".into()),
                },
                    CheckboxListItem { label: "Email" }
                    CheckboxListItem { label: "SMS" }
                }
            });
            assert_eq!(
                html.contains("data-variant=\"detached\""),
                has_message,
                "{html}"
            );
            assert_eq!(html.contains("Status detail"), has_message, "{html}");
            assert_eq!(
                html.contains("aria-describedby=\"channel-status\""),
                has_message
            );
            if has_message {
                assert!(
                    html.contains(&format!("data-type=\"{expected_type}\"")),
                    "{html}"
                );
                assert_eq!(html.matches("id=\"channel-status\"").count(), 1, "{html}");
            }
            let inputs: Vec<_> = html
                .split("<input")
                .skip(1)
                .map(|input| input.split('>').next().unwrap())
                .collect();
            assert_eq!(inputs.len(), 2, "{html}");
            for input in inputs {
                assert_eq!(
                    attribute(input, "aria-invalid"),
                    (status_type == InputStatusType::Error).then_some("true"),
                    "{input}"
                );
            }
        }
    }
}

#[test]
fn disabled_message_is_not_an_individual_items_reason() {
    let html = render_element(rsx! {
        CheckboxList { label: "Channels", disabled_message: "Group maintenance",
            CheckboxListItem { label: "Email", is_disabled: true }
            CheckboxListItem { label: "SMS" }
        }
    });
    assert!(!html.contains("Group maintenance") && !html.contains("role=\"tooltip\""));
    assert!(!html.contains("aria-describedby="), "{html}");
    let inputs: Vec<_> = html
        .split("<input")
        .skip(1)
        .map(|input| input.split('>').next().unwrap())
        .collect();
    assert_eq!(inputs.len(), 2);
    assert_eq!(attribute(inputs[0], "aria-disabled"), Some("true"));
    assert_eq!(attribute(inputs[1], "aria-disabled"), None);
    assert!(inputs.iter().all(|input| !input.contains(" disabled")));
}

fn attribute<'a>(html: &'a str, name: &str) -> Option<&'a str> {
    html.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

#[test]
fn omitted_group_flags_leave_a_visible_label_and_editable_standalone_rows() {
    let html = render_element(rsx! {
        CheckboxList { label: "Delivery channels",
            CheckboxListItem { label: "Email", is_checked: CheckboxIndicatorState::Checked }
            CheckboxListItem { label: "SMS" }
        }
    });
    assert!(html.contains("data-density=\"balanced\""), "{html}");
    assert!(!html.contains("data-dividers="), "{html}");
    assert!(!html.contains("field-label__marker"), "{html}");
    let group = html.split_once(" role=\"group\"").unwrap().1;
    let label_id = attribute(group.split('>').next().unwrap(), "aria-labelledby").unwrap();
    let label = html.split_once(&format!("id=\"{label_id}\"")).unwrap().1;
    assert!(
        label
            .split_once('<')
            .unwrap()
            .0
            .ends_with(">Delivery channels"),
        "{html}"
    );
    // Row checkboxes intentionally hide their native labels; only the group label is visible.
    let label_attributes = label.split('>').next().unwrap();
    assert_eq!(
        attribute(label_attributes, "data-label-hidden"),
        None,
        "{html}"
    );
    let inputs: Vec<_> = html
        .split("<input")
        .skip(1)
        .map(|input| input.split('>').next().unwrap())
        .collect();
    assert_eq!(inputs.len(), 2, "{html}");
    assert_eq!(attribute(inputs[0], "data-checked"), Some("true"));
    assert_eq!(attribute(inputs[1], "data-checked"), Some("false"));
    for input in inputs {
        for absent in ["aria-disabled", "aria-readonly", "aria-invalid"] {
            assert_eq!(attribute(input, absent), None, "{input}");
        }
        assert!(
            !input.contains(" required") && !input.contains(" readonly"),
            "{input}"
        );
    }
    assert!(!html.contains("data-variant=\"detached\""), "{html}");
}
