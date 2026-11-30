use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    CheckboxIndicatorState, CheckboxList, CheckboxListItem, FieldStatusInput, FormLayout,
    FormLayoutDirection, FormOptionality, InputStatusType, ListDensity, SizeValue,
};

fn attribute<'a>(html: &'a str, name: &str) -> Option<&'a str> {
    html.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

#[test]
fn group_references_its_label_and_both_descriptions() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CheckboxList { label: "Notifications", description: "Choose channels", density: ListDensity::Compact,
                "aria-describedby": "external", status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Review charges".into()), message_id: Some("charges".into()), },
                li { "Email" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let labelled = attribute(&html, "aria-labelledby").unwrap();
    let described = attribute(&html, "aria-describedby").unwrap();
    let ids: Vec<_> = described.split_whitespace().collect();
    assert_eq!(ids.len(), 3, "{html}");
    assert_eq!((ids[0], ids[2]), ("external", "charges"));
    for id in [labelled, ids[1], ids[2]] {
        assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
    }
    assert!(
        html.contains("role=\"group\"") && html.contains("data-density=\"compact\""),
        "{html}"
    );
}

#[test]
fn detached_status_uses_one_resolvable_reference_even_with_an_invalid_id() {
    for invalid_id in ["", " \t", "two tokens"] {
        let html = render_element(rsx! {
            p { id: "caller-name", "Channels" }
            p { id: "caller-description", "Contact settings" }
            CheckboxList { id: "notifications", label: "Notifications", is_label_hidden: true,
                aria_labelledby: "caller-name", aria_describedby: "caller-description",
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Review charges".into()), message_id: Some(invalid_id.into()), },
                CheckboxListItem { label: "Email", is_checked: CheckboxIndicatorState::Checked }
            }
        });
        let (before_role, after_role) = html.split_once(" role=\"group\"").unwrap();
        let (before_group, group_prefix) = before_role.rsplit_once('<').unwrap();
        let group = format!("{group_prefix}{}", after_role.split('>').next().unwrap());
        assert_eq!(attribute(&group, "id"), Some("notifications"), "{html}");
        assert!(!group.contains("tabindex="), "{html}");
        let labels = attribute(&group, "aria-labelledby").unwrap();
        let (label_id, caller_name) = labels.split_once(' ').unwrap();
        assert!(
            before_group.contains(&format!("id=\"{label_id}\"")),
            "{html}"
        );
        assert_eq!(caller_name, "caller-name", "{html}");
        let described_by = attribute(&group, "aria-describedby").unwrap();
        let (caller_description, status_id) = described_by.split_once(' ').unwrap();
        assert_eq!(caller_description, "caller-description", "{html}");
        assert_eq!(status_id, label_id.replace("-label", "-status"), "{html}");
        let (list, after_list) = html.split_once("</ul>").unwrap();
        assert!(
            list.contains("type=\"checkbox\"") && list.contains("data-checked=\"true\""),
            "{html}"
        );
        assert!(
            after_list.contains(&format!("id=\"{status_id}\"")),
            "{html}"
        );
        assert!(
            after_list.contains("data-variant=\"detached\"")
                && after_list.contains("Review charges"),
            "{html}"
        );
    }
}

#[test]
fn status_without_a_message_does_not_leave_a_description_reference() {
    for message in [None, Some(String::new())] {
        let html = render_element(rsx! {
            CheckboxList { label: "Notifications", status: FieldStatusInput {
                status_type: InputStatusType::Warning, message, message_id: Some("charges".into()),
            },
                CheckboxListItem { label: "Email" }
            }
        });
        assert!(!html.contains("aria-describedby="), "{html}");
        assert!(
            !html.contains("charges") && !html.contains("data-variant=\"detached\""),
            "{html}"
        );
    }
}

#[test]
fn form_optionality_marks_the_group_label_without_requiring_rows() {
    for (default_optionality, is_optional, has_marker) in [
        (FormOptionality::Required, false, false),
        (FormOptionality::Required, true, true),
        (FormOptionality::Optional, true, false),
    ] {
        let html = render_element(rsx! {
            FormLayout { default_optionality,
                CheckboxList { label: "Notifications", is_optional,
                    CheckboxListItem { label: "Email" }
                }
            }
        });
        assert_eq!(html.contains("field-label__marker"), has_marker, "{html}");
        assert!(html.contains("type=\"checkbox\""), "{html}");
        assert!(
            !html.contains(" required") && !html.contains(" aria-required"),
            "{html}"
        );
    }
}

#[test]
fn required_marker_respects_layout_and_conflicting_optionality() {
    for (default_optionality, is_optional, marker) in [
        (FormOptionality::Optional, false, Some("Required")),
        (FormOptionality::Required, false, None),
        (FormOptionality::Required, true, Some("Optional")),
    ] {
        let html = render_element(rsx! {
            FormLayout { default_optionality,
                CheckboxList { label: "Notifications", is_required: true, is_optional,
                    CheckboxListItem { label: "Email" }
                }
            }
        });
        assert_eq!(html.contains("field-label__marker"), marker.is_some());
        if let Some(marker) = marker {
            assert!(html.contains(marker), "{html}");
        }
        // No per-row required prop or unsupported `aria-required` on the group.
        assert!(!html.contains(" aria-required="), "{html}");
    }
}

#[test]
fn group_availability_and_status_reach_each_checkbox() {
    let html = render_element(rsx! {
        CheckboxList { label: "Notifications", is_disabled: true, disabled_message: "Managed by your administrator",
            description: "Choose channels", "aria-describedby": "caller", "aria-disabled": "false",
            status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Select a channel".into()), message_id: Some("error".into()) },
            CheckboxListItem { label: "Email", description: Some("Weekly updates".into()) }
            CheckboxListItem { label: "SMS" }
        }
    });
    let group = html
        .split_once(" role=\"group\"")
        .unwrap()
        .1
        .split('>')
        .next()
        .unwrap();
    assert_eq!(attribute(group, "aria-disabled"), Some("true"));
    let ids: Vec<_> = attribute(group, "aria-describedby")
        .unwrap()
        .split_whitespace()
        .collect();
    assert_eq!(ids.len(), 4);
    assert_eq!((ids[0], ids[2]), ("caller", "error"));
    assert!(html.contains(&format!("id=\"{}\"", ids[3])));
    assert_eq!(html.matches("role=\"tooltip\"").count(), 1);
    for (index, input) in html.split("<input").skip(1).enumerate() {
        let input = input.split('>').next().unwrap();
        assert_eq!(attribute(input, "aria-disabled"), Some("true"));
        assert_eq!(attribute(input, "aria-invalid"), Some("true"));
        let described: Vec<_> = attribute(input, "aria-describedby")
            .unwrap()
            .split_whitespace()
            .collect();
        assert_eq!(described.len(), if index == 0 { 2 } else { 1 });
        assert_eq!(described.last(), Some(&ids[3]));
        assert!(!input.contains(" disabled"), "{input}");
    }
    let html = render_element(rsx! {
        CheckboxList { label: "Notifications", is_read_only: true, disabled_message: "Unused reason",
            CheckboxListItem { label: "Email", is_checked: CheckboxIndicatorState::Checked }
        }
    });
    let input = html
        .split_once("<input")
        .unwrap()
        .1
        .split('>')
        .next()
        .unwrap();
    assert_eq!(attribute(input, "aria-readonly"), Some("true"));
    assert_eq!(attribute(input, "data-checked"), Some("true"));
    assert!(
        !html.contains("aria-disabled") && !html.contains("Unused reason"),
        "{html}"
    );
}

#[test]
fn density_and_style_slots_target_the_field_and_visual_control() {
    let defaults = render_element(
        rsx! { CheckboxList { label: "Default", CheckboxListItem { label: "Email" } } },
    );
    assert!(defaults.contains("data-density=\"balanced\"") && !defaults.contains("data-dividers="));
    for (density, expected_density, expected_size) in [
        (ListDensity::Compact, "compact", "sm"),
        (ListDensity::Spacious, "spacious", "md"),
    ] {
        let html = render_element(rsx! {
            CheckboxList { label: "Notifications", density, has_dividers: true, width: SizeValue::Pixels(320.0),
                container_class: "outer-slot", container_style: "--outer-test:1",
                control_class: "visual-slot", control_style: "--control-test:1",
                CheckboxListItem { label: "Email" }
            }
        });
        let field = html.split('>').next().unwrap();
        assert!(attribute(field, "class").unwrap().contains("outer-slot"));
        assert_eq!(
            attribute(field, "style"),
            Some("width:320px;--outer-test:1")
        );
        let control = html
            .split("<div")
            .find(|tag| tag.contains("astryx-checkbox-list__group"))
            .unwrap()
            .split('>')
            .next()
            .unwrap();
        assert!(attribute(control, "class").unwrap().contains("visual-slot"));
        assert_eq!(attribute(control, "style"), Some("--control-test:1"));
        let input = html
            .split_once("<input")
            .unwrap()
            .1
            .split('>')
            .next()
            .unwrap();
        assert!(attribute(input, "style").is_none());
        assert!(
            html.contains(&format!("data-density=\"{expected_density}\""))
                && html.contains("data-dividers=\"true\"")
        );
        assert!(html.contains(&format!(
            "astryx-checkbox-input__control\" data-size=\"{expected_size}\""
        )));
    }
    let horizontal = render_element(rsx! {
        FormLayout { direction: FormLayoutDirection::HorizontalLabels,
            CheckboxList { label: "Notifications", container_class: "unused-slot", control_class: "visual-slot",
                CheckboxListItem { label: "Email" }
            }
        }
    });
    assert!(!horizontal.contains("unused-slot") && horizontal.contains("visual-slot"));
}
