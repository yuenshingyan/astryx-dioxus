use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    FieldStatusInput, FormLayout, FormLayoutDirection, FormOptionality, IndicatorSize, InputGroup,
    InputStatusType, RadioList, RadioListItem, RadioListOrientation,
};

#[test]
fn group_links_name_and_descriptions_without_imposing_native_validation() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            FormLayout { default_optionality: FormOptionality::Required,
                RadioList { label: "Delivery", orientation: RadioListOrientation::Horizontal, description: "Choose one option",
                    "aria-labelledby": "extra-name", "aria-describedby": "extra-description",
                    status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Choose a method".into()), message_id: Some("delivery-error".into()) },
                    input { r#type: "radio", name: "delivery" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let labelled_by = html
        .split("aria-labelledby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let mut ids = labelled_by.split_whitespace();
    assert!(
        html.contains(&format!("id=\"{}\"", ids.next().unwrap())),
        "{html}"
    );
    assert_eq!(ids.next(), Some("extra-name"));
    for expected in [
        "role=\"radiogroup\"",
        "data-orientation=\"horizontal\"",
        "aria-required=\"true\"",
        "aria-invalid=\"true\"",
        "aria-describedby=\"extra-description ",
        " delivery-error\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains(" required"), "{html}");
}

#[test]
fn group_disabled_state_takes_precedence_over_caller_aria_disabled() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RadioList { label: "Default", html_name: "default-option",
                RadioListItem { label: "Email", value: "email" }
            }
            RadioList { label: "Caller true", html_name: "aria-only", value: "email", "aria-disabled": true,
                RadioListItem { label: "Email", value: "email" }
            }
            RadioList { label: "Caller false", "aria-disabled": "false",
                input { r#type: "radio", name: "caller-option" }
            }
            RadioList { label: "Disabled", html_name: "blocked-option", is_disabled: true, "aria-disabled": "false",
                RadioListItem { label: "Email", value: "email" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let groups: Vec<_> = html.split("role=\"radiogroup\"").skip(1).collect();
    assert_eq!(groups.len(), 4, "{html}");
    for (group, expected) in groups
        .iter()
        .zip([None, Some("true"), Some("false"), Some("true")])
    {
        let opening_tag = group.split('>').next().unwrap();
        let mut values = opening_tag
            .split(" aria-disabled=\"")
            .skip(1)
            .map(|value| value.split('"').next().unwrap());
        assert_eq!(values.next(), expected, "{opening_tag}");
        assert_eq!(values.next(), None, "{opening_tag}");
    }

    for (group, name, is_disabled) in [
        (groups[0], "default-option", false),
        (groups[1], "aria-only", false),
        (groups[2], "caller-option", false),
        (groups[3], "blocked-option", true),
    ] {
        let (_, input) = group.split_once("<input ").unwrap();
        let (input, _) = input.split_once('>').unwrap();
        assert!(input.contains("type=\"radio\""), "{input}");
        assert!(input.contains(&format!("name=\"{name}\"")), "{input}");
        assert_eq!(input.contains(" disabled"), is_disabled, "{input}");
    }
}

#[test]
fn controlled_groups_have_distinct_native_names_and_one_selected_option() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RadioList { label: "Delivery", value: "second", on_change: |_| {},
                RadioListItem { label: "First", value: "first" }
                RadioListItem { label: "Second", value: "second" }
            }
            RadioList { label: "Pickup", value: "", on_change: |_| {}, size: IndicatorSize::Small,
                RadioListItem { label: "First", value: "first" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let groups: Vec<_> = html.split("role=\"radiogroup\"").skip(1).collect();
    assert_eq!(groups.len(), 2, "{html}");
    for (group, size) in groups.iter().zip(["md", "sm"]) {
        let tag = group.split('>').next().unwrap();
        assert!(tag.contains("data-orientation=\"vertical\""), "{tag}");
        assert!(tag.contains(&format!("data-size=\"{size}\"")), "{tag}");
    }
    let names: Vec<_> = html
        .split(" name=\"")
        .skip(1)
        .map(|tail| tail.split('"').next().unwrap())
        .collect();
    assert_eq!(names.len(), 3, "{html}");
    assert!(!names[0].is_empty());
    assert_eq!(names[0], names[1]);
    assert_ne!(names[0], names[2]);
    let inputs: Vec<_> = html
        .split("<input ")
        .skip(1)
        .map(|tail| tail.split('>').next().unwrap())
        .collect();
    assert_eq!(inputs.len(), 3, "{html}");
    assert!(!inputs[0].contains(" checked"), "{html}");
    assert!(inputs[1].contains(" checked"), "{html}");
    assert!(!inputs[2].contains(" checked"), "{html}");
}

#[test]
fn disabled_reason_describes_the_group_and_its_radios_without_enabling_item_disabled() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RadioList { label: "Enabled", disabled_message: "Must not appear",
                RadioListItem { label: "Individually disabled", value: "off", is_disabled: true }
            }
            RadioList { label: "Disabled", is_disabled: true, disabled_message: "Owners only",
                value: "team", on_change: |_| {},
                RadioListItem { label: "Team", value: "team", description: Some("For teams".into()) }
                RadioListItem { label: "Unavailable", value: "unavailable", is_disabled: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(!html.contains("Must not appear"), "{html}");
    let reason = html
        .split(" aria-describedby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(html.contains(&format!("id=\"{reason}\"")), "{html}");
    assert!(html.contains("role=\"tooltip\""), "{html}");
    assert!(html.contains("Owners only"), "{html}");
    let inputs: Vec<_> = html
        .split("<input ")
        .skip(1)
        .map(|tail| tail.split('>').next().unwrap())
        .collect();
    assert!(
        inputs[0].contains(" disabled") && !inputs[0].contains("aria-describedby"),
        "{html}"
    );
    assert!(
        !inputs[1].contains(" disabled") && inputs[1].contains("aria-disabled=\"true\""),
        "{html}"
    );
    let descriptions = inputs[1]
        .split("aria-describedby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let (item_description, group_reason) = descriptions.split_once(' ').unwrap();
    assert!(
        html.contains(&format!("id=\"{item_description}\"")),
        "{html}"
    );
    assert_eq!(group_reason, reason);
    assert!(
        inputs[2].contains(" disabled") && !inputs[2].contains("aria-disabled"),
        "{html}"
    );
}

#[test]
fn field_part_styles_target_the_outer_field_and_the_radiogroup() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RadioList { label: "Plan", is_label_hidden: true, width: Some("280px".into()), label_tooltip: "Compare available plans",
                container_class: "outer-target", container_style: "border:0",
                control_class: "control-target", control_style: "gap:6px", is_required: true, is_optional: true,
                status: FieldStatusInput { status_type: InputStatusType::Warning, message: Some("Estimated price".into()), message_id: None },
                RadioListItem { label: "Team", value: "team" }
            }
            FormLayout { direction: FormLayoutDirection::HorizontalLabels, default_optionality: FormOptionality::Optional,
                RadioList { label: "Aligned", container_class: "ignored-aligned", control_class: "aligned-control",
                    is_required: true, is_optional: true,
                    status: FieldStatusInput { status_type: InputStatusType::Success, message: Some("Confirmed".into()), message_id: None },
                    RadioListItem { label: "Team", value: "team" }
                }
            }
            InputGroup { label: "Settings",
                RadioList { label: "Nested", container_class: "ignored-nested", control_class: "nested-control",
                    status: FieldStatusInput { status_type: InputStatusType::Error, message: None, message_id: Some("not-rendered".into()) },
                    RadioListItem { label: "Team", value: "team" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "data-label-hidden=\"true\"",
        "width:280px;border:0",
        "aria-label=\"About Plan\"",
        "data-type=\"warning\"",
        "Estimated price",
        "data-type=\"success\"",
        "Confirmed",
        "aria-invalid=\"true\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    for unexpected in [
        "ignored-aligned",
        "ignored-nested",
        "not-rendered",
        "aria-required=",
        " required=",
        ">Required</span>",
    ] {
        assert!(
            !html.contains(unexpected),
            "unexpected {unexpected}: {html}"
        );
    }
    let tag_with = |marker: &str| html.split('>').find(|tag| tag.contains(marker)).unwrap();
    assert!(tag_with("outer-target").contains("astryx-field"));
    assert!(tag_with("outer-target").contains("width:280px"));
    assert!(tag_with("control-target").contains("role=\"radiogroup\""));
    assert!(tag_with("control-target").contains("gap:6px"));
    for marker in ["aligned-control", "nested-control"] {
        assert!(tag_with(marker).contains("role=\"radiogroup\""));
    }
}
