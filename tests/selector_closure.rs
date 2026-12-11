use dioxus::prelude::*;

use astryx_dioxus::{
    ElementSize, FieldStatusInput, InputStatusType, SelectorEntry, SelectorIndicatorPosition,
    SelectorStatusVariant, SelectorVariant, SelectorWithOptions,
};

fn render<F: Fn() -> Element + Clone + 'static>(render: F) -> String {
    // Callback props must be constructed while the component's runtime is active.
    let mut dom = VirtualDom::new_with_props(|render: F| render(), render);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn options() -> Vec<SelectorEntry> {
    vec!["Editor".into(), "Viewer".into()]
}

fn field_status(status_type: InputStatusType, has_message: bool) -> FieldStatusInput {
    FieldStatusInput {
        status_type,
        message: has_message.then(|| "Review this choice".into()),
        message_id: Some("selector-closure-status".into()),
    }
}

fn trigger(html: &str) -> &str {
    let start = html.find("<button").expect("selector trigger");
    &html[start..html[start..].find("</button>").expect("trigger end") + start]
}

#[test]
fn defaults_to_medium_input_and_end_indicator() {
    let html = render(move || {
        rsx! {
            SelectorWithOptions { label: "Role", options: options(), value: Some("Editor".into()),
                on_change: |_| (),
            }
        }
    });
    assert!(html.contains("data-size=\"md\""), "{html}");
    assert!(html.contains("data-variant=\"input\""), "{html}");
    assert_indicator_rows(&html, SelectorIndicatorPosition::End, true);
}

#[test]
fn all_sizes_and_variants_reach_the_control() {
    for (size, size_name) in [
        (ElementSize::Small, "sm"),
        (ElementSize::Medium, "md"),
        (ElementSize::Large, "lg"),
    ] {
        for (variant, variant_name) in [
            (SelectorVariant::Input, "input"),
            (SelectorVariant::Secondary, "secondary"),
            (SelectorVariant::Ghost, "ghost"),
        ] {
            let html = render(move || {
                rsx! {
                    SelectorWithOptions { label: "Role", options: options(), value: None,
                        on_change: |_| (), size: Some(size), variant,
                    }
                }
            });
            assert!(
                html.contains(&format!("data-size=\"{size_name}\"")),
                "{html}"
            );
            assert!(
                html.contains(&format!("data-variant=\"{variant_name}\"")),
                "{html}"
            );
        }
    }
}

#[test]
fn status_matrix_preserves_severity_message_placement_and_description() {
    for (status_type, severity) in [
        (InputStatusType::Error, "error"),
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Success, "success"),
    ] {
        for variant in [
            SelectorVariant::Input,
            SelectorVariant::Secondary,
            SelectorVariant::Ghost,
        ] {
            for status_variant in [
                SelectorStatusVariant::Auto,
                SelectorStatusVariant::Attached,
                SelectorStatusVariant::Detached,
                SelectorStatusVariant::Tooltip,
            ] {
                for has_message in [false, true] {
                    let html = render(move || {
                        rsx! {
                            SelectorWithOptions { label: "Role", options: options(), value: None,
                                on_change: |_| (), variant, status_variant,
                                status: Some(field_status(status_type, has_message)),
                            }
                        }
                    });
                    assert!(
                        html.contains(&format!("data-status=\"{severity}\"")),
                        "{html}"
                    );
                    let trigger = trigger(&html);
                    assert_eq!(
                        trigger.contains("aria-invalid=\"true\""),
                        status_type == InputStatusType::Error,
                        "{html}"
                    );
                    let is_tooltip = status_variant == SelectorStatusVariant::Tooltip;
                    let is_attached = variant == SelectorVariant::Input
                        && matches!(
                            status_variant,
                            SelectorStatusVariant::Auto | SelectorStatusVariant::Attached
                        );
                    assert_eq!(
                        trigger.contains("astryx-rich-selector__chevron"),
                        !(is_tooltip || is_attached),
                        "status icon replaces the chevron only for attached/tooltip: {html}"
                    );
                    assert_eq!(html.contains("Review this choice"), has_message, "{html}");
                    assert_eq!(
                        trigger.contains("aria-describedby="),
                        has_message,
                        "no dangling description when message is absent: {html}"
                    );
                    assert_eq!(
                        html.contains("role=\"tooltip\""),
                        is_tooltip && has_message,
                        "{html}"
                    );
                    assert_eq!(
                        html.contains("id=\"selector-closure-status\""),
                        !is_tooltip && has_message,
                        "{html}"
                    );
                    if has_message && !is_tooltip {
                        assert!(html.contains("data-astryx-field-status="), "{html}");
                        let placement = if is_attached { "attached" } else { "detached" };
                        assert!(
                            html.contains(&format!("data-variant=\"{placement}\"")),
                            "non-input attached requests must fall back to detached: {html}"
                        );
                        assert!(
                            trigger.contains("aria-describedby=\"selector-closure-status\""),
                            "{html}"
                        );
                        assert!(
                            html.contains(&format!("data-type=\"{severity}\"")),
                            "{html}"
                        );
                    }
                    if has_message && is_tooltip {
                        assert!(trigger.contains("-trigger-tooltip\""), "{html}");
                        // Status icons share the BEM prefix but are not inline feedback.
                        assert!(!html.contains("data-astryx-field-status="), "{html}");
                    }
                }
            }
        }
    }
}

fn assert_indicator_rows(html: &str, position: SelectorIndicatorPosition, has_selection: bool) {
    let rows: Vec<_> = html
        .split("class=\"astryx-rich-selector__row\"")
        .skip(1)
        .collect();
    assert_eq!(rows.len(), 2, "{html}");
    for (index, row) in rows.iter().enumerate() {
        // The next row's opening tag is included, but its contents are not.
        let is_selected = has_selection && index == 0;
        assert!(
            row.contains(&format!("aria-selected=\"{is_selected}\"")),
            "{row}"
        );
        assert_eq!(
            row.matches("<svg").count(),
            usize::from(is_selected),
            "{row}"
        );
        if is_selected {
            let icon = row.find("<svg").expect("selected checkmark");
            let content = row
                .find("astryx-rich-selector__row-content")
                .expect("row content");
            assert_eq!(
                icon < content,
                position == SelectorIndicatorPosition::Start,
                "{row}"
            );
        } else {
            let body = &row[row.find('>').expect("row opening tag") + 1..];
            assert!(
                body.starts_with("<div class=\"astryx-rich-selector__row-content\""),
                "unselected rows have no leading mark or empty placeholder: {row}"
            );
            assert!(
                body.contains("</div></div></div>"),
                "content and row close without a trailing empty mark: {row}"
            );
        }
    }
}

#[test]
fn indicators_use_logical_start_or_end_and_unselected_rows_have_no_mark_slot() {
    for indicator_position in [
        SelectorIndicatorPosition::Start,
        SelectorIndicatorPosition::End,
    ] {
        for has_selection in [false, true] {
            let html = render(move || {
                rsx! {
                    SelectorWithOptions { label: "Role", options: options(),
                        value: has_selection.then(|| "Editor".into()), on_change: |_| (),
                        indicator_position,
                    }
                }
            });
            assert_indicator_rows(&html, indicator_position, has_selection);
        }
    }
}
