use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    FieldStatusInput, FieldStatusPlacement, InputStatusType, MultiSelector, SelectorChoice,
};

fn choices() -> Vec<SelectorChoice> {
    vec![SelectorChoice {
        value: "name".into(),
        label: "Name".into(),
        is_disabled: false,
    }]
}

fn select_tag(html: &str) -> &str {
    let start = html.find("<select ").expect("native selector");
    let end = html[start..].find('>').expect("select opening tag");
    &html[start..start + end + 1]
}

#[test]
fn native_status_severities_and_inline_placements() {
    for (status_type, severity) in [
        (InputStatusType::Error, "error"),
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Success, "success"),
    ] {
        for (status_variant, placement) in [
            (FieldStatusPlacement::Attached, "attached"),
            (FieldStatusPlacement::Detached, "detached"),
        ] {
            let html = render_element(rsx! {
                MultiSelector {
                    label: "Columns", options: choices(), value: vec!["name".into()],
                    on_change: move |_| {},
                    status: FieldStatusInput {
                        status_type,
                        message: Some("Validation feedback".into()),
                        message_id: Some("columns-feedback".into()),
                    },
                    status_variant,
                }
            });
            let select = select_tag(&html);
            assert!(
                select.contains(&format!("data-status=\"{severity}\"")),
                "{html}"
            );
            assert!(
                select.contains("aria-describedby=\"columns-feedback\""),
                "{html}"
            );
            assert_eq!(
                select.contains("aria-invalid=\"true\""),
                status_type == InputStatusType::Error,
                "{html}"
            );
            for expected in [
                "id=\"columns-feedback\"".to_owned(),
                format!("data-variant=\"{placement}\""),
                "Validation feedback".to_owned(),
            ] {
                assert!(html.contains(&expected), "missing {expected}: {html}");
            }
        }
    }
}

#[test]
fn native_status_defaults_to_attached() {
    let html = render_element(rsx! {
        MultiSelector {
            label: "Columns", options: choices(), value: vec![], on_change: move |_| {},
            status: FieldStatusInput {
                status_type: InputStatusType::Warning,
                message: Some("Review columns".into()),
                message_id: None,
            },
        }
    });
    assert!(html.contains("data-variant=\"attached\""), "{html}");
}

#[test]
fn native_disabled_loading_required_switches_are_independent() {
    for is_disabled in [false, true] {
        for is_loading in [false, true] {
            for is_required in [false, true] {
                let html = render_element(rsx! {
                    MultiSelector {
                        label: "Columns", options: choices(), value: vec!["name".into()],
                        html_name: "columns", on_change: move |_| {},
                        is_disabled, is_loading, is_required,
                    }
                });
                let select = select_tag(&html);
                assert_eq!(select.contains(" disabled"), is_disabled, "{html}");
                assert_eq!(select.contains(" required"), is_required, "{html}");
                assert_eq!(
                    select.contains("aria-required=\"true\""),
                    is_required,
                    "{html}"
                );
                assert_eq!(select.contains("aria-busy=\"true\""), is_loading, "{html}");
                assert_eq!(html.contains("astryx-spinner"), is_loading, "{html}");
                assert!(select.contains("name=\"columns\""), "{html}");
                assert!(html.contains("data-astryx-selected=\"true\""), "{html}");
            }
        }
    }
}
