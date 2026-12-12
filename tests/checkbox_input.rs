use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CheckboxIndicatorState, CheckboxInput, CheckboxInputLabelIcon, FieldStatusInput, IndicatorSize,
    InputStatusType, SizeValue,
};

#[test]
fn mixed_checkbox_renders_native_label_and_description_relationships() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CheckboxInput { id: "alerts", label: "Alerts", description: "Some alerts enabled", value: CheckboxIndicatorState::Indeterminate }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "data-size=\"md\"",
        "type=\"checkbox\"",
        "id=\"alerts\"",
        "for=\"alerts\"",
        "aria-checked=\"mixed\"",
        "aria-describedby=\"alerts-desc\"",
        "id=\"alerts-desc\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    for unexpected in [
        "data-label-hidden",
        "aria-busy",
        "aria-disabled",
        "aria-readonly",
        "aria-required",
        "Optional",
    ] {
        assert!(
            !html.contains(unexpected),
            "unexpected {unexpected}: {html}"
        );
    }
}

#[test]
fn hidden_label_stays_linked_and_semantic_icon_resolves() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CheckboxInput { id: "schedule", label: "Schedule", description: "Starts next week",
                value: CheckboxIndicatorState::Checked, is_label_hidden: true,
                label_icon: CheckboxInputLabelIcon::Name("calendar".to_owned()),
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "for=\"schedule\" data-label-hidden=\"true\"",
        "Schedule",
        "aria-describedby=\"schedule-desc\"",
        "id=\"schedule-desc\"",
        "Starts next week",
        "class=\"astryx-icon__glyph\" aria-hidden=\"true\"><svg",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("data-hit-area"), "{html}");
}

#[test]
fn row_hover_scope_depends_on_disabled_not_loading() {
    for (is_disabled, is_loading) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut dom = VirtualDom::new_with_props(
            |(is_disabled, is_loading)| {
                rsx! {
                    CheckboxInput { label: "Backups", html_name: "backups", value: CheckboxIndicatorState::Checked,
                        is_disabled, is_loading,
                    }
                }
            },
            (is_disabled, is_loading),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let (_, row) = html
            .split_once("<div class=\"astryx-checkbox-input__row\"")
            .unwrap();
        let (row_attrs, _) = row.split_once('>').unwrap();
        let (_, input) = html.split_once("<input ").unwrap();
        let (input_attrs, _) = input.split_once('>').unwrap();
        assert_eq!(
            row_attrs.contains(" data-astryx-indicator-scope"),
            !is_disabled,
            "{html}"
        );
        assert_eq!(
            html.matches("data-astryx-indicator-scope").count(),
            usize::from(!is_disabled),
            "{html}"
        );
        assert_eq!(
            input_attrs.contains(" aria-disabled=\"true\""),
            is_disabled,
            "{html}"
        );
        assert_eq!(input_attrs.contains(" form=\"\""), is_disabled, "{html}");
        assert_eq!(
            input_attrs.contains(" name=\"backups\""),
            !is_disabled,
            "{html}"
        );
        assert!(!input_attrs.contains(" disabled"), "{html}");
        assert_eq!(
            input_attrs.contains(" aria-busy=\"true\""),
            is_loading,
            "{html}"
        );
        assert_eq!(html.contains("astryx-spinner"), is_loading, "{html}");
    }
}

#[test]
fn disabled_reason_and_label_options_render_with_native_relationships() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CheckboxInput {
                label: "Backups", value: CheckboxIndicatorState::Checked,
                is_disabled: true, disabled_message: "Managed by your administrator", is_optional: true,
                size: IndicatorSize::Small, width: SizeValue::Pixels(180.0),
                label_icon: CheckboxInputLabelIcon::Content(rsx! { span { "Artwork" } }),
            }
            CheckboxInput {
                label: "Terms", value: CheckboxIndicatorState::Unchecked,
                is_read_only: true, is_required: true, is_optional: true,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let reason = html
        .split_once("aria-describedby=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    assert!(html.contains(&format!("id=\"{reason}\"")), "{html}");
    for expected in [
        "style=\"width:180px\"",
        "data-size=\"sm\"",
        "role=\"tooltip\"",
        "Managed by your administrator",
        "Artwork",
        "aria-readonly=\"true\"",
        "aria-required=\"true\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("Optional").count(), 1, "{html}");
    assert!(!html.contains("data-hit-area="), "{html}");
}

#[test]
fn every_status_links_its_message_and_only_error_is_invalid() {
    for status_type in [
        InputStatusType::Error,
        InputStatusType::Warning,
        InputStatusType::Success,
    ] {
        let mut dom = VirtualDom::new_with_props(
            |status_type| {
                rsx! {
                    CheckboxInput {
                        id: "choice", label: "Choice", description: "Extra context",
                        value: CheckboxIndicatorState::Unchecked,
                        width: SizeValue::Pixels(240.0),
                        status: FieldStatusInput {
                            status_type, message: Some("Status details".to_owned()),
                            message_id: Some("custom-status".to_owned()),
                        },
                    }
                }
            },
            status_type,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let input = html
            .split_once("<input ")
            .unwrap()
            .1
            .split('>')
            .next()
            .unwrap();
        assert!(
            html.starts_with("<div class=\"astryx-checkbox-input\" style=\"width:240px\""),
            "width must size the entire field: {html}"
        );
        for expected in [
            "for=\"choice\"",
            "id=\"choice-desc\"",
            "Extra context",
            "id=\"custom-status\"",
            "Status details",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        assert!(
            input.contains("aria-describedby=\"choice-desc custom-status\""),
            "{html}"
        );
        let severity = match status_type {
            InputStatusType::Error => "error",
            InputStatusType::Warning => "warning",
            InputStatusType::Success => "success",
        };
        assert!(
            html.contains(&format!("data-type=\"{severity}\"")),
            "{html}"
        );
        assert_eq!(
            input.contains("aria-invalid=\"true\""),
            status_type == InputStatusType::Error,
            "{html}"
        );
        if status_type != InputStatusType::Error {
            assert!(!input.contains("aria-invalid"), "{html}");
        }
    }
}

#[test]
fn explicit_required_preserves_native_validation_and_reports_status() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            form {
                CheckboxInput { label: "Terms", html_name: "terms", value: CheckboxIndicatorState::Unchecked, is_required: true }
                CheckboxInput { label: "Updates", html_name: "updates", value: CheckboxIndicatorState::Unchecked }
                CheckboxInput { label: "Policy", html_name: "policy", value: CheckboxIndicatorState::Unchecked, is_required: true,
                    status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Accept the policy".to_owned()), message_id: None },
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let input = |name| {
        html.split("<input ")
            .skip(1)
            .filter_map(|part| part.split_once('>').map(|(attrs, _)| attrs))
            .find(|attrs| attrs.contains(&format!(" name=\"{name}\"")))
            .unwrap_or_else(|| panic!("missing input named {name}: {html}"))
    };

    for (name, is_invalid) in [("terms", false), ("policy", true)] {
        let attrs = input(name);
        assert!(attrs.contains("type=\"checkbox\""), "{attrs}");
        assert!(attrs.contains(" required"), "{attrs}");
        assert!(attrs.contains(" aria-required=\"true\""), "{attrs}");
        assert!(
            attrs.contains(&format!(" aria-invalid=\"{is_invalid}\"")),
            "{attrs}"
        );
        assert!(!attrs.contains(" form="), "{attrs}");
    }

    let attrs = input("updates");
    for unexpected in [" required", " aria-required", " aria-invalid"] {
        assert!(
            !attrs.contains(unexpected),
            "unexpected {unexpected}: {attrs}"
        );
    }
}
