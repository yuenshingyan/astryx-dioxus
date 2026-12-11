use dioxus::prelude::*;

use astryx_dioxus::{
    ElementSize, FieldStatusInput, FieldStatusPlacement, InputGroup, InputStatusType,
    InternationalizationProvider, TimeInput, TimeInputHourFormat, TimeInputNativePicker,
    TimeInputPresentation,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn input_tag<'a>(html: &'a str, id: &str) -> &'a str {
    let id = format!(" id=\"{id}\"");
    html.split('<')
        .filter_map(|part| part.split_once('>'))
        .map(|(tag, _)| tag)
        .find(|tag| tag.starts_with("input ") && tag.contains(&id))
        .unwrap_or_else(|| panic!("Missing input {id}: {html}"))
}

#[test]
fn placeholder_labels_descriptions_and_base_attributes_target_the_semantic_input() {
    let html = render(|| {
        rsx! {
            TimeInput { id: "empty-default", label: "Select appointment" }
            TimeInput { id: "empty-custom", label: "Reservation", placeholder: "Pick reservation",
                description: "Local clock", label_tooltip: "Use your local time",
                "aria-describedby": "external-help", "aria-labelledby": "external-label",
                "data-contract": "focused-input", title: "Appointment control" }
            TimeInput { id: "native-base", label: "Native reservation",
                presentation: TimeInputPresentation::Native,
                "data-contract": "native-input", "aria-describedby": "external-help" }
        }
    });
    let default = input_tag(&html, "empty-default");
    assert!(
        default.contains("placeholder=\"Select a time\""),
        "{default}"
    );
    assert!(html.contains("for=\"empty-default\""));
    assert!(html.contains("Select appointment"));
    let custom = input_tag(&html, "empty-custom");
    for expected in [
        "placeholder=\"Pick reservation\"",
        "aria-describedby=\"empty-custom-description external-help\"",
        "aria-labelledby=\"empty-custom-label external-label\"",
        "data-contract=\"focused-input\"",
        "title=\"Appointment control\"",
    ] {
        assert!(custom.contains(expected), "{expected}: {custom}");
    }
    assert!(html.contains("Local clock") && html.contains("Use your local time"));
    let native = input_tag(&html, "native-base");
    assert!(native.contains("type=\"time\"") && native.contains("data-contract=\"native-input\""));
    assert!(native.contains("aria-describedby=\"external-help\""));
    assert_eq!(html.matches("data-contract=\"focused-input\"").count(), 1);
    assert_eq!(html.matches("data-contract=\"native-input\"").count(), 1);
}

#[test]
fn caller_status_severity_optional_message_and_placement_preserve_accessibility() {
    for severity in [
        InputStatusType::Warning,
        InputStatusType::Error,
        InputStatusType::Success,
    ] {
        for placement in [
            FieldStatusPlacement::Attached,
            FieldStatusPlacement::Detached,
        ] {
            for has_message in [false, true] {
                for has_tooltip in [false, true] {
                    let mut dom = VirtualDom::new_with_props(
                        |(severity, placement, has_message, has_tooltip): (
                            InputStatusType,
                            FieldStatusPlacement,
                            bool,
                            bool,
                        )| {
                            rsx! {
                                TimeInput { label: "Status contract", id: "status-contract",
                                    status: FieldStatusInput {
                                        status_type: severity,
                                        message: has_message.then(|| "Caller feedback".to_owned()),
                                        message_id: None,
                                    },
                                    status_variant: placement, has_status_tooltip: has_tooltip,
                                }
                            }
                        },
                        (severity, placement, has_message, has_tooltip),
                    );
                    dom.rebuild_in_place();
                    let html = dioxus_ssr::render(&dom);
                    let tag = input_tag(&html, "status-contract");
                    assert_eq!(
                        tag.contains("aria-invalid=\"true\""),
                        severity == InputStatusType::Error,
                        "{html}"
                    );
                    assert_eq!(
                        tag.contains("status-contract-status"),
                        has_message,
                        "{html}"
                    );
                    assert_eq!(html.contains("Caller feedback"), has_message, "{html}");
                    assert!(
                        html.contains(&format!(
                            "data-status=\"{}\"",
                            match severity {
                                InputStatusType::Warning => "warning",
                                InputStatusType::Error => "error",
                                InputStatusType::Success => "success",
                            }
                        )),
                        "{html}"
                    );
                    assert_eq!(
                        html.contains("role=\"tooltip\""),
                        has_message && has_tooltip,
                        "{html}"
                    );
                    if has_message && !has_tooltip {
                        assert!(
                            html.contains(&format!(
                                "data-variant=\"{}\"",
                                match placement {
                                    FieldStatusPlacement::Attached => "attached",
                                    FieldStatusPlacement::Detached => "detached",
                                }
                            )),
                            "{html}"
                        );
                    }
                }
            }
        }
    }
    let html = render(|| {
        rsx! {
            TimeInput { id: "default-status", label: "Default status",
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Default attached".to_owned()), message_id: None } }
        }
    });
    assert!(html.contains("data-variant=\"attached\""), "{html}");
}

#[test]
fn sizes_defaults_and_optionality_preserve_control_contract() {
    let default = render(|| rsx! { TimeInput { id: "default", label: "Default", value: "14:30" } });
    assert!(default.contains("data-size=\"md\""));
    for absent in [
        "aria-busy",
        "aria-disabled",
        "aria-required",
        "readonly",
        "astryx-input-clear-button",
        "astryx-spinner",
    ] {
        assert!(!default.contains(absent), "{absent}: {default}");
    }
    let html = render(|| {
        rsx! {
            TimeInput { id: "small", label: "Small", size: ElementSize::Small,
                value: "14:30", has_clear: true, is_required: true }
            TimeInput { id: "large", label: "Large", size: ElementSize::Large,
                value: "14:30:45", has_seconds: true, is_loading: true,
                is_optional: true, is_required: true, is_label_hidden: true,
                presentation: TimeInputPresentation::Native }
            InputGroup { label: "Zoned time",
                span { "From" }
                TimeInput { id: "grouped", label: "Local", value: "14:30" }
                span { "UTC" }
            }
        }
    });
    assert!(html.contains("data-size=\"sm\"") && html.contains("data-size=\"lg\""));
    assert!(html.contains("Clear Small"));
    assert!(html.contains("data-label-hidden=\"true\""));
    assert!(html.contains("is_optional and is_required are mutually exclusive"));
    assert!(input_tag(&html, "small").contains("aria-required=\"true\""));
    let large = input_tag(&html, "large");
    assert!(large.contains("value=\"14:30:45\"") && large.contains("step=\"1\""));
    assert!(large.contains("aria-busy=\"true\""));
    assert!(!large.contains(" required") && !large.contains("aria-required"));
    assert!(html.contains("astryx-spinner") && html.contains("astryx-time-input__clock"));
    assert!(html.contains("From") && html.contains("UTC"));
    assert!(input_tag(&html, "grouped").contains("aria-labelledby=\"grouped-label\""));
}

#[test]
fn explicit_presentations_override_every_legacy_selector() {
    let html = render(|| {
        rsx! {
            for (index, picker) in [TimeInputNativePicker::Touch, TimeInputNativePicker::Always,
                TimeInputNativePicker::Never].into_iter().enumerate() {
                TimeInput { id: "text-{index}", label: "Typed", native_picker: picker,
                    presentation: TimeInputPresentation::TextInput }
                TimeInput { id: "alias-{index}", label: "Alias", native_picker: picker,
                    presentation: TimeInputPresentation::Popover }
                TimeInput { id: "native-{index}", label: "Native", native_picker: picker,
                    presentation: TimeInputPresentation::Native, has_seconds: true,
                    increment: 15.0, value: "14:30:45" }
            }
            TimeInput { id: "adaptive", label: "Adaptive",
                presentation: TimeInputPresentation::AdaptiveNative }
        }
    });
    for index in 0..3 {
        for prefix in ["text", "alias"] {
            let tag = input_tag(&html, &format!("{prefix}-{index}"));
            assert!(tag.contains("type=\"text\""), "{tag}");
        }
        let tag = input_tag(&html, &format!("native-{index}"));
        for expected in ["type=\"time\"", "step=\"1\"", "value=\"14:30:45\""] {
            assert!(tag.contains(expected), "{tag}");
        }
    }
    assert!(input_tag(&html, "adaptive").contains("type=\"text\""));
    assert!(!html.contains("role=\"dialog\""), "{html}");
}

#[test]
fn formats_recipe_preserves_period_seconds_and_posted_iso_precision() {
    let html = render(|| {
        rsx! {
            TimeInput { id: "twelve-seconds", label: "12-hour seconds", value: "00:05:09",
                html_name: "twelve", has_seconds: true,
                hour_format: TimeInputHourFormat::TwelveHour }
            TimeInput { id: "twenty-four-seconds", label: "24-hour seconds", value: "23:59:58",
                html_name: "precise", has_seconds: true,
                hour_format: TimeInputHourFormat::TwentyFourHour }
            TimeInput { id: "noon", label: "Noon", value: "12:05", html_name: "minutes",
                hour_format: TimeInputHourFormat::TwelveHour }
        }
    });
    for (id, expected) in [
        ("twelve-seconds", "12:05:09 AM"),
        ("twenty-four-seconds", "23:59:58"),
        ("noon", "12:05 PM"),
    ] {
        let tag = input_tag(&html, id);
        assert!(tag.contains("type=\"text\""), "{tag}");
        assert!(tag.contains(&format!("value=\"{expected}\"")), "{tag}");
    }
    for (name, expected) in [
        ("twelve", "00:05:09"),
        ("precise", "23:59:58"),
        ("minutes", "12:05"),
    ] {
        assert!(
            html.split('<').any(|tag| tag.starts_with("input ")
                && tag.contains("type=\"hidden\"")
                && tag.contains(&format!("name=\"{name}\""))
                && tag.contains(&format!("value=\"{expected}\""))),
            "{name}: {html}"
        );
    }
}

#[test]
fn provider_hour_cycle_preferences_and_fixed_formats_control_closed_text() {
    let html = render(|| {
        rsx! {
            InternationalizationProvider { locale: "en-GB-u-hc-h12",
                TimeInput { id: "prefer-12", label: "Preference", value: "14:30" }
                TimeInput { id: "fixed-24", label: "Fixed", value: "14:30",
                    hour_format: TimeInputHourFormat::TwentyFourHour }
                TimeInput { id: "native-24", label: "Native", value: "14:30",
                    presentation: TimeInputPresentation::Native,
                    hour_format: TimeInputHourFormat::TwentyFourHour }
            }
            InternationalizationProvider { locale: "en-US-u-hc-h23",
                TimeInput { id: "prefer-24", label: "Preference", value: "14:30" }
                TimeInput { id: "fixed-12", label: "Fixed", value: "14:30",
                    hour_format: TimeInputHourFormat::TwelveHour }
                TimeInput { id: "native-12", label: "Native", value: "14:30",
                    presentation: TimeInputPresentation::Native,
                    hour_format: TimeInputHourFormat::TwelveHour }
            }
        }
    });
    for (id, expected) in [
        ("prefer-12", "2:30 PM"),
        ("fixed-24", "14:30"),
        ("prefer-24", "14:30"),
        ("fixed-12", "2:30 PM"),
        ("native-24", "14:30"),
        ("native-12", "14:30"),
    ] {
        let tag = input_tag(&html, id);
        assert!(tag.contains(&format!("value=\"{expected}\"")), "{tag}");
    }
    assert_eq!(
        html.matches("class=\"astryx-time-input__overlay\"").count(),
        2
    );
    assert!(html.contains(">14:30</span>"), "{html}");
    assert!(html.contains(">2:30 PM</span>"), "{html}");
}
