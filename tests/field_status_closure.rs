use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{FieldStatus, FieldStatusVariant, InputStatusType};

#[path = "../examples/showcase/field_status.rs"]
mod showcase;

use showcase::FieldStatusExamples;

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
fn basic_recipe_preserves_pinned_detached_error_success_pair() {
    let html = render_element(rsx! { FieldStatusExamples {} });
    let basic = html
        .split_once("FieldStatus — Basic</h2>")
        .and_then(|(_, rest)| rest.split_once("<h2>FieldStatus</h2>"))
        .expect("both named catalog examples")
        .0;
    assert!(
        basic.contains("below a checkbox, switch, or custom control"),
        "{basic}"
    );
    assert_eq!(basic.matches("data-variant=\"detached\"").count(), 2);
    assert_eq!(basic.matches("data-type=\"error\"").count(), 1);
    assert_eq!(basic.matches("data-type=\"success\"").count(), 1);
    assert!(!basic.contains("data-type=\"warning\""), "{basic}");
    assert!(basic.contains("This field is required"), "{basic}");
    assert!(basic.contains("Your changes have been saved"), "{basic}");
    assert!(
        basic.find("This field is required") < basic.find("Your changes have been saved"),
        "{basic}"
    );
    assert_eq!(basic.matches("astryx-field-status-icon").count(), 2);
}

#[test]
fn showcase_recipe_preserves_pinned_trio_and_initial_attached_control() {
    let html = render_element(rsx! { FieldStatusExamples {} });
    let showcase = html
        .split_once("<h2>FieldStatus</h2>")
        .and_then(|(_, rest)| rest.split_once("Repeated form validation"))
        .expect("showcase before the separate validation recipe")
        .0;
    assert_eq!(showcase.matches("data-variant=\"detached\"").count(), 3);
    for (severity, message) in [
        ("error", "This field is required"),
        ("warning", "This username is already taken by another team"),
        ("success", "Your changes have been saved"),
    ] {
        assert_eq!(
            showcase
                .matches(&format!("data-type=\"{severity}\""))
                .count(),
            1
        );
        assert!(showcase.contains(message), "{showcase}");
    }
    assert!(showcase.contains("Attached to a control"), "{showcase}");
    assert!(showcase.contains("Change validation status"), "{showcase}");
    assert!(
        showcase.contains("for=\"field-status-input\""),
        "{showcase}"
    );
    assert!(showcase.contains("id=\"field-status-input\""), "{showcase}");
    assert!(
        !showcase.contains("id=\"field-status-current\""),
        "{showcase}"
    );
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
