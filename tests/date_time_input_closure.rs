use dioxus::prelude::*;

use astryx_dioxus::{
    DateTimeInput, ElementSize, EntryErrorBehavior, FieldStatusInput, InputStatusType,
};

#[test]
fn defaults_keep_both_segments_enabled_optional_and_without_end_actions() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DateTimeInput { id: "defaults", label: "Appointment", value: "2026-03-10T14:30" }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("for=\"defaults\""), "{html}");
    assert!(html.contains("aria-label=\"Appointment time\""), "{html}");
    assert!(!html.contains("data-label-hidden"));
    assert!(!html.contains("astryx-field-label__marker"));
    assert!(!html.contains("astryx-input-clear-button"));
    assert!(!html.contains("astryx-spinner"));
    for input in html.split('<').filter(|tag| tag.starts_with("input ")) {
        for forbidden in [
            "readonly",
            "required",
            "aria-disabled",
            "aria-busy",
            " disabled",
        ] {
            assert!(!input.contains(forbidden), "{input}");
        }
    }
}

#[test]
fn helper_tooltip_width_and_empty_segment_placeholders_are_forwarded() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DateTimeInput { id: "details", label: "Appointment", width: Some(480.into()),
                description: "Choose a local slot", label_tooltip: "Scheduling information" }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("width:480px"), "{html}");
    assert!(html.contains("Choose a local slot"), "{html}");
    assert!(html.contains("Scheduling information"), "{html}");
    assert!(html.contains("aria-label=\"About Appointment\""), "{html}");
    assert!(html.contains("Select a date"), "{html}");
    assert!(html.contains("Select a time"), "{html}");
    for input in html.split('<').filter(|tag| tag.starts_with("input ")) {
        assert!(
            input.contains("aria-describedby=\"details-desc\""),
            "{input}"
        );
        assert!(input.contains("data-empty=\"true\""), "{input}");
    }
}

#[test]
fn controlled_minute_and_second_values_render_one_gregorian_form_value() {
    for (value, has_seconds, time, step) in [
        ("2026-03-10T14:30", false, "14:30", "60"),
        ("2026-03-10T14:30:45", true, "14:30:45", "1"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(value, has_seconds): (String, bool)| {
                rsx! {
                    DateTimeInput { label: "Appointment", value, has_seconds, html_name: "schedule" }
                }
            },
            (value.to_owned(), has_seconds),
        );
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("value=\"2026-03-10\""), "{html}");
        assert!(html.contains(&format!("value=\"{time}\"")), "{html}");
        assert!(html.contains(&format!("step=\"{step}\"")), "{html}");
        let hidden = html
            .split('<')
            .find(|tag| tag.contains("type=\"hidden\""))
            .unwrap();
        assert!(hidden.contains("name=\"schedule\""), "{hidden}");
        assert!(hidden.contains(&format!("value=\"{value}\"")), "{hidden}");
    }
}

#[test]
fn sizes_and_caller_statuses_apply_to_both_segments_under_either_entry_policy() {
    for (size, expected_size) in [
        (None, "md"),
        (Some(ElementSize::Small), "sm"),
        (Some(ElementSize::Medium), "md"),
        (Some(ElementSize::Large), "lg"),
    ] {
        for (severity, expected_status) in [
            (InputStatusType::Warning, "warning"),
            (InputStatusType::Error, "error"),
            (InputStatusType::Success, "success"),
        ] {
            for policy in [
                EntryErrorBehavior::Complete,
                EntryErrorBehavior::BlurOrEnter,
            ] {
                for has_message in [false, true] {
                    let mut dom = VirtualDom::new_with_props(
                        |(size, severity, policy, has_message): (
                            Option<ElementSize>,
                            InputStatusType,
                            EntryErrorBehavior,
                            bool,
                        )| {
                            rsx! {
                                DateTimeInput {
                                    id: "appointment", label: "Appointment", size,
                                    value: "2026-03-10T14:30", entry_error_behavior: policy,
                                    status: FieldStatusInput {
                                        status_type: severity,
                                        message: has_message.then(|| "Caller feedback".to_owned()),
                                        message_id: None,
                                    },
                                }
                            }
                        },
                        (size, severity, policy, has_message),
                    );
                    dom.rebuild_in_place();
                    let html = dioxus_ssr::render(&dom);
                    assert!(
                        html.contains(&format!("data-size=\"{expected_size}\"")),
                        "{html}"
                    );
                    // Inspect only the segment wrappers, not FieldStatus's own severity.
                    let segments = html
                        .split('<')
                        .filter(|tag| {
                            tag.starts_with("div class=\"astryx-date-time-input__segment\"")
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(segments.len(), 2, "{html}");
                    for segment in segments {
                        assert!(segment.contains(&format!("data-status=\"{expected_status}\"")));
                    }
                    let inputs = html
                        .split('<')
                        .filter(|tag| tag.starts_with("input "))
                        .collect::<Vec<_>>();
                    assert_eq!(inputs.len(), 2, "{html}");
                    for input in inputs {
                        assert_eq!(
                            input.contains("aria-invalid=\"true\""),
                            severity == InputStatusType::Error
                        );
                        assert_eq!(
                            input.contains("aria-describedby=\"appointment-status\""),
                            has_message
                        );
                    }
                    assert_eq!(html.contains("Caller feedback"), has_message);
                    if has_message {
                        assert!(html.contains("data-variant=\"detached\""), "{html}");
                    }
                }
            }
        }
    }
}
