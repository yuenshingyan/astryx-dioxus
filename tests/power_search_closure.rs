use dioxus::prelude::*;
use dioxus_ssr::render as render_dom;

use astryx_dioxus::{
    ElementSize, FieldStatusInput, FieldStatusPlacement, InputStatusType, PowerSearchClause,
    PowerSearchConfig, PowerSearchConfiguredField, PowerSearchFilterValue, PowerSearchPresentation,
    PowerSearchWithConfig,
};

fn config() -> PowerSearchConfig {
    PowerSearchConfig::for_table(
        "Closure",
        [PowerSearchConfiguredField::table_text("title", "Title")],
    )
}

fn filters() -> Vec<PowerSearchClause> {
    vec![
        PowerSearchClause {
            field: "title".into(),
            operator: "contains".into(),
            value: PowerSearchFilterValue::String("locked".into()),
            is_read_only: true,
        },
        PowerSearchClause {
            field: "title".into(),
            operator: "contains".into(),
            value: PowerSearchFilterValue::String("editable".into()),
            is_read_only: false,
        },
    ]
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render_dom(&dom)
}

#[test]
fn every_presentation_server_renders_popover_before_mount() {
    let html = render(|| {
        rsx! {
            for presentation in [PowerSearchPresentation::Popover, PowerSearchPresentation::BottomSheet, PowerSearchPresentation::Adaptive] {
                PowerSearchWithConfig { config: config(), filters: Vec::new(), on_change: |_| {}, presentation }
            }
        }
    });
    assert_eq!(html.matches("role=\"combobox\"").count(), 3);
    assert_eq!(html.matches("aria-expanded=\"false\"").count(), 3);
    assert!(!html.contains("aria-haspopup=\"dialog\""), "{html}");
}

#[test]
fn size_severity_and_status_placement_matrix() {
    for (size, size_name) in [
        (ElementSize::Small, "sm"),
        (ElementSize::Medium, "md"),
        (ElementSize::Large, "lg"),
    ] {
        for (severity, severity_name) in [
            (InputStatusType::Warning, "warning"),
            (InputStatusType::Error, "error"),
            (InputStatusType::Success, "success"),
        ] {
            for placement in [
                FieldStatusPlacement::Attached,
                FieldStatusPlacement::Detached,
            ] {
                let mut dom = VirtualDom::new_with_props(matrix_case, (size, severity, placement));
                dom.rebuild_in_place();
                let html = render_dom(&dom);
                assert!(
                    html.contains(&format!("data-size=\"{size_name}\"")),
                    "{html}"
                );
                assert!(
                    html.contains(&format!("data-status=\"{severity_name}\"")),
                    "{html}"
                );
                assert_eq!(
                    html.contains("aria-invalid=\"true\""),
                    severity == InputStatusType::Error,
                    "{html}"
                );
                assert!(
                    html.contains("aria-describedby=\"closure-status\""),
                    "{html}"
                );
                assert!(html.contains("id=\"closure-status\""), "{html}");
                assert_eq!(
                    html.contains("astryx-field__control-status"),
                    placement == FieldStatusPlacement::Attached,
                    "{html}"
                );
            }
        }
    }
}

fn matrix_case(
    (size, severity, placement): (ElementSize, InputStatusType, FieldStatusPlacement),
) -> Element {
    rsx! {
        PowerSearchWithConfig { config: config(), filters: Vec::new(), on_change: |_| {}, size,
            status: FieldStatusInput { status_type: severity, message: Some("Feedback".into()), message_id: Some("closure-status".into()) },
            status_variant: placement,
        }
    }
}

#[test]
fn defaults_keep_label_accessible_and_only_editable_tokens_removable() {
    let html = render(
        || rsx! { PowerSearchWithConfig { config: config(), filters: filters(), on_change: |_| {} } },
    );
    assert!(html.contains("data-label-hidden=\"true\""), "{html}");
    assert!(html.contains("aria-label=\"Search\""), "{html}");
    assert!(html.contains("data-size=\"md\""), "{html}");
    assert!(html.contains(">Clear all<"), "{html}");
    assert_eq!(
        html.matches("class=\"astryx-token__remove\"").count(),
        1,
        "{html}"
    );
    let input = html
        .split("<input ")
        .nth(1)
        .unwrap()
        .split('>')
        .next()
        .unwrap();
    assert!(
        !input.contains("readonly") && !input.contains("disabled"),
        "{input}"
    );
}

#[test]
fn hidden_clear_visible_label_readonly_and_disabled_states() {
    let html = render(|| {
        rsx! {
            PowerSearchWithConfig { config: config(), filters: filters(), on_change: |_| {}, has_clear: false, is_label_hidden: false, label: "Visible label" }
            PowerSearchWithConfig { config: config(), filters: filters(), on_change: |_| {}, is_read_only: true }
            PowerSearchWithConfig { config: config(), filters: filters(), on_change: |_| {}, is_disabled: true }
        }
    });
    assert!(!html.contains(">Clear all<"), "{html}");
    assert_eq!(
        html.matches("class=\"astryx-token__remove\"").count(),
        1,
        "{html}"
    );
    assert!(html.contains("Visible label"), "{html}");
    let inputs = html
        .split("<input ")
        .skip(1)
        .map(|part| part.split('>').next().unwrap())
        .collect::<Vec<_>>();
    assert!(!inputs[0].contains("readonly"), "{html}");
    assert!(inputs[1].contains("readonly"), "{html}");
    assert!(!inputs[1].contains("aria-disabled"), "{html}");
    assert!(
        inputs[2].contains("readonly") && inputs[2].contains("aria-disabled=\"true\""),
        "{html}"
    );
    assert!(
        inputs[2]
            .split_whitespace()
            .any(|attribute| attribute == "disabled" || attribute.starts_with("disabled=")),
        "{html}"
    );
}
