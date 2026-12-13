use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{FieldStatusInput, FieldStatusPlacement, InputStatusType, NumberInput};

// EventHandler construction must happen while Dioxus is rendering a component.
fn status_case((placement, severity): (FieldStatusPlacement, InputStatusType)) -> Element {
    rsx! {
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
    }
}

fn message_less_error_case(message: Option<String>) -> Element {
    rsx! {
        NumberInput {
            label: "Amount", value: 2.0,
            description: "Committed amount",
            status: FieldStatusInput {
                status_type: InputStatusType::Error,
                message,
                message_id: Some("unused-status".into()),
            },
        }
    }
}

#[test]
fn number_input_message_less_caller_error_keeps_invalidity_without_dangling_status_id() {
    for message in [None, Some(String::new())] {
        let mut dom = VirtualDom::new_with_props(message_less_error_case, message);
        dom.rebuild_in_place();
        let html = render(&dom);
        let control = html
            .split("<input ")
            .nth(1)
            .unwrap()
            .split('>')
            .next()
            .unwrap();
        assert!(control.contains("aria-invalid=\"true\""), "{html}");
        assert!(control.contains("aria-valuenow=\"2\""), "{html}");
        assert!(control.contains("aria-describedby=\""), "{html}");
        assert!(html.contains("Committed amount"), "{html}");
        assert!(!html.contains("unused-status"), "{html}");
        assert!(!html.contains("data-astryx-field-status="), "{html}");
        assert!(html.contains("astryx-number-input__status-icon"), "{html}");
        assert!(!control.contains("data-rejected"), "{html}");
    }
}

fn value_case(value: Option<f64>) -> Element {
    rsx! {
        NumberInput { label: "Amount", value, on_change: move |_| {} }
    }
}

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
            let mut dom = VirtualDom::new_with_props(status_case, (placement, severity));
            dom.rebuild_in_place();
            let html = render(&dom);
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
        let mut dom = VirtualDom::new_with_props(value_case, value);
        dom.rebuild_in_place();
        let html = render(&dom);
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
