use dioxus::prelude::*;

use astryx_dioxus::{
    DateTimeInput, ElementSize, EntryErrorBehavior, FieldStatusInput, InputStatusType,
};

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
