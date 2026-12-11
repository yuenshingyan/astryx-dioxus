use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{FieldStatusInput, FieldStatusPlacement, InputStatusType, NumberInput};

#[test]
fn number_input_status_severity_and_placement_matrix_describes_the_control() {
    for placement in [
        FieldStatusPlacement::Attached,
        FieldStatusPlacement::Detached,
    ] {
        for (severity, name) in [
            (InputStatusType::Error, "error"),
            (InputStatusType::Warning, "warning"),
            (InputStatusType::Success, "success"),
        ] {
            let html = render_element(rsx! {
                NumberInput {
                    label: "Amount", value: 0.0,
                    on_change: move |_| {},
                    status_variant: placement,
                    status: FieldStatusInput {
                        status_type: severity,
                        message: Some("Caller message".into()),
                        message_id: Some("amount-status".into()),
                    },
                }
            });
            let control = html
                .split("<input ")
                .nth(1)
                .unwrap()
                .split('>')
                .next()
                .unwrap();
            assert!(
                control.contains("aria-describedby=\"amount-status\""),
                "{html}"
            );
            assert_eq!(
                control.contains("aria-invalid=\"true\""),
                severity == InputStatusType::Error
            );
            assert!(html.contains(&format!("data-status=\"{name}\"")), "{html}");
            let variant = match placement {
                FieldStatusPlacement::Attached => "attached",
                FieldStatusPlacement::Detached => "detached",
            };
            assert!(
                html.contains(&format!("data-variant=\"{variant}\"")),
                "{html}"
            );
            assert!(html.contains("id=\"amount-status\""), "{html}");
            assert!(html.contains("Caller message"), "{html}");
            assert_eq!(
                html.contains("astryx-number-input__status-icon"),
                placement == FieldStatusPlacement::Attached
            );
        }
    }
}

#[test]
fn number_input_defaults_and_option_value_preserve_zero_and_empty() {
    for (value, expected) in [(None, ""), (Some(0.0), "0"), (Some(2.5), "2.5")] {
        let html = render_element(rsx! {
            NumberInput { label: "Amount", value, on_change: move |_| {} }
        });
        let control = html
            .split("<input ")
            .nth(1)
            .unwrap()
            .split('>')
            .next()
            .unwrap();
        assert!(control.contains(&format!("value=\"{expected}\"")), "{html}");
        assert_eq!(control.contains("aria-valuenow="), value.is_some());
        for attribute in [
            " readonly",
            " disabled",
            " required",
            "autofocus",
            "aria-required",
        ] {
            assert!(!control.contains(attribute), "{attribute}: {html}");
        }
        assert!(control.contains("inputmode=\"decimal\""), "{html}");
        assert!(html.contains("data-size=\"md\""), "{html}");
        assert!(!html.contains("astryx-input-clear-button"), "{html}");
        assert!(!html.contains("data-label-hidden=\"true\""), "{html}");
    }
}
