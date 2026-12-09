use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{FieldStatus, FieldStatusVariant, InputStatusType};

#[test]
fn all_severities_preserve_description_and_presentation_contracts() {
    for (status, name) in [
        (InputStatusType::Error, "error"),
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Success, "success"),
    ] {
        for is_detached in [false, true] {
            let html = if is_detached {
                render_element(rsx! {
                    FieldStatus {
                        id: "feedback",
                        r#type: status,
                        message: "Localized feedback",
                        variant: FieldStatusVariant::DETACHED,
                    }
                })
            } else {
                render_element(rsx! {
                    FieldStatus {
                        id: "feedback",
                        r#type: status,
                        message: "Localized feedback",
                    }
                })
            };
            let variant = if is_detached { "detached" } else { "attached" };
            for expected in [
                "id=\"feedback\"".to_string(),
                format!("data-type=\"{name}\""),
                format!("data-variant=\"{variant}\""),
                "Localized feedback".to_string(),
            ] {
                assert!(html.contains(&expected), "{html}");
            }
            assert_eq!(html.contains("astryx-field-status-icon"), is_detached);
            assert_eq!(html.contains("aria-hidden=\"true\""), is_detached);
            assert!(!html.contains("role="), "{html}");
            assert!(!html.contains("aria-live="), "{html}");
            if is_detached {
                assert!(
                    html.find("astryx-field-status-icon") < html.find("Localized feedback"),
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn optional_id_and_empty_message_do_not_hide_the_description_root() {
    let html = render_element(rsx! {
        FieldStatus { r#type: InputStatusType::Warning, message: "" }
    });
    assert!(html.contains("astryx-field-status"), "{html}");
    assert!(html.contains("data-type=\"warning\""), "{html}");
    assert!(html.contains("data-variant=\"attached\""), "{html}");
    for absent in [" id=", "aria-hidden=", "aria-live=", "role="] {
        assert!(!html.contains(absent), "{html}");
    }
}
