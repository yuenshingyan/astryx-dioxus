use dioxus::prelude::*;

use astryx_dioxus::{
    ElementSize, FieldStatusInput, Icon, IconSize, InputGroup, InputStatusType, SelectorEntry,
    SelectorIndicatorPosition, SelectorOption, SelectorOptionData, SelectorPresentation,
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

#[test]
fn rich_defaults_leave_all_eight_flags_false_and_use_popover() {
    let html = render(|| {
        rsx! {
            SelectorWithOptions { label: "Role", options: options(), value: Some("Editor".into()),
                on_change: |_| (), html_name: "role",
            }
        }
    });
    let button = trigger(&html);
    assert!(button.contains("role=\"combobox\""), "{html}");
    assert!(button.contains("aria-haspopup=\"listbox\""), "{html}");
    for attribute in [
        "aria-disabled",
        "aria-readonly",
        "aria-required",
        "aria-busy",
    ] {
        assert!(!button.contains(attribute), "{attribute}: {html}");
    }
    for absent in [
        "astryx-rich-selector__clear",
        "astryx-rich-selector__search",
        "astryx-spinner",
        "astryx-field-label__marker",
        "data-label-hidden",
    ] {
        assert!(!html.contains(absent), "{absent}: {html}");
    }
    assert!(html.contains("popover=\"manual\""), "{html}");
    assert!(html.contains("data-sheet=\"false\""), "{html}");
    assert!(
        html.contains("type=\"hidden\" name=\"role\" value=\"Editor\""),
        "{html}"
    );
}

#[test]
fn explicit_flags_enable_clear_search_hidden_label_optionality_and_loading() {
    for is_required in [false, true] {
        let html = render(move || {
            rsx! {
                SelectorWithOptions { label: "Role", options: options(), value: Some("Editor".into()),
                    on_change: |_| (), has_clear: true, has_search: true, is_label_hidden: true,
                    is_optional: !is_required, is_required, is_loading: true,
                }
            }
        });
        assert!(html.contains("astryx-rich-selector__clear"), "{html}");
        assert!(html.contains("astryx-rich-selector__search"), "{html}");
        assert!(html.contains("data-label-hidden=\"true\""), "{html}");
        assert!(html.contains("astryx-field-label__marker"), "{html}");
        assert!(
            html.contains(if is_required { "Required" } else { "Optional" }),
            "{html}"
        );
        assert_eq!(
            html.contains("aria-required=\"true\""),
            is_required,
            "{html}"
        );
        assert!(trigger(&html).contains("aria-busy=\"true\""), "{html}");
        assert!(html.contains("astryx-spinner"), "{html}");
    }
}

#[test]
fn explicit_and_adaptive_presentations_have_expected_initial_surface() {
    for (presentation, is_sheet) in [
        (SelectorPresentation::Popover, false),
        (SelectorPresentation::BottomSheet, true),
        (SelectorPresentation::Adaptive, false),
    ] {
        let html = render(move || {
            rsx! {
                SelectorWithOptions { label: "Role", options: options(), value: None,
                    on_change: |_| (), presentation,
                }
            }
        });
        assert!(
            html.contains(&format!("data-sheet=\"{is_sheet}\"")),
            "{html}"
        );
        assert_eq!(
            trigger(&html).contains("aria-haspopup=\"dialog\""),
            is_sheet,
            "{html}"
        );
        assert_eq!(html.contains("popover=\"manual\""), !is_sheet, "{html}");
    }
}

#[test]
fn read_only_removes_editing_surface_and_disabled_takes_precedence() {
    for is_disabled in [false, true] {
        let html = render(move || {
            rsx! {
                SelectorWithOptions { label: "Role", options: options(), value: Some("Editor".into()),
                    on_change: |_| (), html_name: "role", is_read_only: true, is_disabled,
                    has_clear: true, has_search: true, disabled_message: "Permission required",
                }
            }
        });
        let button = trigger(&html);
        assert!(
            !button.contains(" disabled="),
            "trigger stays focusable: {html}"
        );
        assert_eq!(
            button.contains("aria-readonly=\"true\""),
            !is_disabled,
            "{html}"
        );
        assert_eq!(
            button.contains("aria-disabled=\"true\""),
            is_disabled,
            "{html}"
        );
        assert!(!html.contains("astryx-rich-selector__clear"), "{html}");
        assert_eq!(html.contains("name=\"role\""), !is_disabled, "{html}");
        assert_eq!(html.contains("role=\"listbox\""), is_disabled, "{html}");
        assert_eq!(html.contains("Permission required"), is_disabled, "{html}");
        assert_eq!(
            button.contains("astryx-rich-selector__chevron"),
            is_disabled,
            "{html}"
        );
        if !is_disabled {
            assert!(button.contains("role=\"combobox\""), "{html}");
            assert!(!button.contains("aria-controls="), "{html}");
            assert!(!button.contains("aria-haspopup="), "{html}");
        }
    }
}

#[test]
fn mixed_entries_preserve_order_descriptions_icons_groups_and_disabled_ownership() {
    let html = render(|| {
        rsx! {
            SelectorWithOptions { label: "Mixed", value: Some("editor".into()), on_change: |_| (),
                options: vec![
                    "Plain".into(),
                    SelectorEntry::Divider,
                    SelectorEntry::Section { title: "Team".into(), options: vec![
                        SelectorOptionData { description: Some("Can publish".into()),
                            icon: Some(rsx! { span { "Row artwork" } }),
                            ..SelectorOptionData::new("editor", "Editor") }.into(),
                        SelectorOptionData { is_disabled: true,
                            ..SelectorOptionData::new("admin", "Admin") }.into(),
                    ]},
                ],
            }
        }
    });
    let popup = html.split_once("</button>").expect("trigger").1;
    let plain = popup.find("Plain").expect("string option");
    let divider = popup.find("role=\"separator\"").expect("divider");
    let group = popup
        .find("role=\"group\" aria-label=\"Team\"")
        .expect("section");
    let editor = popup.find("Editor").expect("object label");
    let admin = popup.find("Admin").expect("disabled label");
    assert!(
        plain < divider && divider < group && group < editor && editor < admin,
        "{html}"
    );
    assert!(
        popup.contains("Can publish") && popup.contains("Row artwork"),
        "{html}"
    );
    let rows: Vec<_> = popup.split("role=\"option\"").skip(1).collect();
    assert_eq!(rows.len(), 3, "{html}");
    for (index, row) in rows.iter().enumerate() {
        assert!(
            row.contains(&format!("aria-selected=\"{}\"", index == 1)),
            "{row}"
        );
        assert_eq!(row.contains("aria-disabled=\"true\""), index == 2, "{row}");
        assert!(
            !row.contains("data-highlighted"),
            "closed rows are not highlighted: {row}"
        );
    }
    assert!(
        !trigger(&html).contains("Can publish"),
        "default value is label-only: {html}"
    );
}

#[test]
fn custom_renderers_replace_only_selectable_content_and_preserve_row_semantics() {
    for uses_helper in [false, true] {
        let html = render(move || {
            rsx! {
                SelectorWithOptions { label: "Role", value: Some("editor".into()), on_change: |_| (),
                    options: vec![SelectorOptionData::new("editor", "Editor").into(),
                        SelectorEntry::Divider, SelectorEntry::Section { title: "Team".into(),
                            options: vec!["Viewer".into()] }],
                    render_option: move |option: SelectorOptionData| {
                        if uses_helper {
                            rsx! { SelectorOption { label: format!("Row {}", option.label), description: Some("Custom description".into()) } }
                        } else {
                            rsx! { strong { "Bare {option.label}" } }
                        }
                    },
                    render_value: |option: SelectorOptionData| rsx! { em { "Value {option.value}" } },
                }
            }
        });
        assert!(trigger(&html).contains("<em>Value editor</em>"), "{html}");
        let popup = html.split_once("</button>").expect("trigger").1;
        assert_eq!(popup.matches("role=\"option\"").count(), 2, "{html}");
        assert_eq!(popup.matches("aria-selected=\"true\"").count(), 1, "{html}");
        assert!(
            popup.contains("role=\"separator\"") && popup.contains("aria-label=\"Team\""),
            "{html}"
        );
        assert_eq!(
            popup.matches("astryx-selector-option").count(),
            if uses_helper { 2 } else { 0 },
            "{html}"
        );
        for label in ["Editor", "Viewer"] {
            assert!(
                popup.contains(&if uses_helper {
                    format!("Row {label}")
                } else {
                    format!("<strong>Bare {label}</strong>")
                }),
                "{html}"
            );
        }
    }
}

#[test]
fn labels_descriptions_and_start_artwork_preserve_standalone_and_group_shells() {
    for is_grouped in [false, true] {
        for is_semantic in [false, true] {
            let html = render(move || {
                let start_icon = if is_semantic {
                    rsx! { Icon { icon: "eyeSlash", size: IconSize::Small } }
                } else {
                    rsx! { span { "Caller artwork" } }
                };
                let control = rsx! {
                    SelectorWithOptions { label: "Access", description: "Choose access", is_optional: true,
                        value: Some("private".into()), on_change: |_| (),
                        options: vec![SelectorOptionData { icon: Some(rsx! { span { "Option artwork" } }),
                            ..SelectorOptionData::new("private", "Private") }.into()],
                        start_icon,
                    }
                };
                if is_grouped {
                    rsx! { InputGroup { label: "Access group", {control} } }
                } else {
                    control
                }
            });
            let button = trigger(&html);
            assert!(
                button.contains("aria-labelledby=") && button.contains("aria-describedby="),
                "{html}"
            );
            assert!(
                html.contains("Access") && html.contains("Choose access"),
                "{html}"
            );
            assert!(
                !button.contains("Option artwork"),
                "field artwork replaces default option icon: {html}"
            );
            assert_eq!(button.contains("Caller artwork"), !is_semantic, "{html}");
            assert_eq!(
                button.matches("<svg").count(),
                if is_semantic { 2 } else { 1 },
                "start icon plus chevron: {html}"
            );
            assert_eq!(
                html.contains("astryx-rich-selector-field"),
                !is_grouped,
                "{html}"
            );
            assert_eq!(html.contains("data-grouped=\"true\""), is_grouped, "{html}");
            assert_eq!(
                html.contains("Optional"),
                !is_grouped,
                "group owns optionality: {html}"
            );
        }
    }
}

#[test]
fn default_and_caller_empty_text_and_placeholders_are_suppressed_while_loading() {
    for is_loading in [false, true] {
        for is_custom in [false, true] {
            let html = render(move || {
                rsx! {
                    SelectorWithOptions { label: "Empty", options: vec![], value: None, on_change: |_| (),
                        has_search: true, is_loading,
                        empty_text: is_custom.then(|| rsx! { strong { "No projects" } span { "aria-hidden": "true", "Decoration" } }),
                    }
                }
            });
            assert!(
                html.contains("Select...") && html.contains("placeholder=\"Search...\""),
                "{html}"
            );
            assert_eq!(
                html.contains("astryx-rich-selector__empty"),
                !is_loading,
                "{html}"
            );
            assert_eq!(
                html.contains("No options"),
                !is_loading && !is_custom,
                "{html}"
            );
            assert_eq!(
                html.contains("No projects"),
                !is_loading && is_custom,
                "{html}"
            );
            assert!(
                !html.contains("No results found"),
                "no query is not an empty search: {html}"
            );
        }
    }
    let html = render(|| {
        rsx! {
            SelectorWithOptions { label: "Empty", options: vec![], value: None, on_change: |_| (),
                has_search: true, placeholder: "Pick one", search_placeholder: "Find one" }
        }
    });
    assert!(
        html.contains("Pick one") && html.contains("placeholder=\"Find one\""),
        "{html}"
    );
    assert!(
        !html.contains("Select...") && !html.contains("Search..."),
        "{html}"
    );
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
