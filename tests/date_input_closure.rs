use dioxus::prelude::*;

use astryx_dioxus::{
    DateInput, DateInputFormat, DateInputNativePicker, DateInputPresentation, ElementSize,
    FieldStatusInput, FieldStatusPlacement, InputStatusType,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn input_tag<'a>(html: &'a str, id: &str) -> &'a str {
    let marker = format!("id=\"{id}\"");
    html.split('<')
        .filter_map(|part| part.split_once('>'))
        .map(|(tag, _)| tag)
        .find(|tag| tag.starts_with("input ") && tag.contains(&marker))
        .unwrap_or_else(|| panic!("Missing input {id}: {html}"))
}

#[test]
fn predicate_native_fallback_and_base_attributes_target_semantic_input() {
    let html = render(|| {
        rsx! {
            DateInput { id: "predicate-native", label: "Constrained native",
                presentation: DateInputPresentation::Native,
                date_constraints: vec![Callback::new(|_: String| true)],
                "aria-label": "Actual input", "data-input-target": "yes" }
            DateInput { id: "plain-native", label: "Unconstrained native",
                presentation: DateInputPresentation::Native }
        }
    });
    let constrained = input_tag(&html, "predicate-native");
    assert!(constrained.contains("type=\"text\""), "{constrained}");
    assert!(constrained.contains("role=\"combobox\""), "{constrained}");
    assert!(
        constrained.contains("aria-haspopup=\"dialog\""),
        "{constrained}"
    );
    assert!(
        constrained.contains("aria-expanded=\"false\""),
        "{constrained}"
    );
    assert!(
        constrained.contains("aria-autocomplete=\"none\""),
        "{constrained}"
    );
    assert!(constrained.contains("aria-controls="), "{constrained}");
    assert!(
        constrained.contains("aria-label=\"Actual input\""),
        "{constrained}"
    );
    assert!(
        constrained.contains("data-input-target=\"yes\""),
        "{constrained}"
    );
    assert_eq!(html.matches("data-input-target=\"yes\"").count(), 1);
    let native = input_tag(&html, "plain-native");
    assert!(native.contains("type=\"date\""), "{native}");
    assert!(!native.contains("role=\"combobox\""), "{native}");
}

#[test]
fn disabled_and_busy_surfaces_remain_focusable_without_clear_controls() {
    let html = render(|| {
        rsx! {
            for (name, presentation) in [
                ("typed", DateInputPresentation::Popover),
                ("native", DateInputPresentation::Native),
                ("sheet", DateInputPresentation::BottomSheet),
            ] {
                DateInput { id: format!("{name}-disabled"), label: "Locked", value: "2028-02-12",
                    presentation, is_disabled: true, has_clear: true,
                    disabled_message: "Approval required" }
                DateInput { id: format!("{name}-busy"), label: "Saving", value: "2028-02-12",
                    presentation, is_loading: true, has_clear: true }
            }
        }
    });
    for surface in ["typed", "native", "sheet"] {
        for state in ["disabled", "busy"] {
            let tag = input_tag(&html, &format!("{surface}-{state}"));
            assert!(tag.contains("readonly"), "{tag}");
            assert!(tag.contains("aria-disabled=\"true\""), "{tag}");
            assert!(!tag.contains(" disabled"), "{tag}");
            assert!(!tag.contains("tabindex=\"-1\""), "{tag}");
            assert_eq!(tag.contains("aria-busy=\"true\""), state == "busy", "{tag}");
            assert_eq!(
                tag.contains("aria-describedby="),
                state == "disabled",
                "{tag}"
            );
        }
    }
    assert_eq!(html.matches("Approval required").count(), 3);
    assert_eq!(
        html.matches("class=\"astryx-spinner astryx-spinner__ring ")
            .count(),
        3
    );
    assert!(!html.contains("astryx-input-clear-button"));
}

#[test]
fn all_sizes_and_supported_status_placements_render_each_severity() {
    let html = render(|| {
        rsx! {
            for (size_name, size) in [("sm", ElementSize::Small), ("md", ElementSize::Medium), ("lg", ElementSize::Large)] {
                for placement in [FieldStatusPlacement::Attached, FieldStatusPlacement::Detached] {
                    for severity in [InputStatusType::Warning, InputStatusType::Error, InputStatusType::Success] {
                        DateInput { label: "Date", size, status_variant: placement,
                            status: FieldStatusInput { status_type: severity, message: Some(size_name.into()), message_id: None } }
                    }
                }
            }
            DateInput { id: "defaults", label: "Default", status: FieldStatusInput {
                status_type: InputStatusType::Warning, message: Some("Default status".into()), message_id: None } }
        }
    });
    // Mounted picker markup also has size/status attributes; only the DateInput
    // entry owns the field attributes under test.
    let entries: Vec<_> = html
        .split('<')
        .filter_map(|part| part.split_once('>'))
        .map(|(tag, _)| tag)
        .filter(|tag| tag.starts_with("div ") && tag.contains("class=\"astryx-date-input__entry\""))
        .collect();
    assert_eq!(entries.len(), 19);
    for (size, count) in [("sm", 6), ("md", 7), ("lg", 6)] {
        assert_eq!(
            entries
                .iter()
                .filter(|tag| tag.contains(&format!("data-size=\"{size}\"")))
                .count(),
            count,
            "DateInput entry size {size}"
        );
    }
    for (severity, count) in [("warning", 7), ("error", 6), ("success", 6)] {
        assert_eq!(
            entries
                .iter()
                .filter(|tag| tag.contains(&format!("data-status=\"{severity}\"")))
                .count(),
            count,
            "DateInput entry severity {severity}"
        );
    }
    assert_eq!(html.matches("data-variant=\"attached\"").count(), 10);
    assert_eq!(html.matches("data-variant=\"detached\"").count(), 9);
    assert_eq!(html.matches("aria-invalid=\"true\"").count(), 6);
    assert!(!input_tag(&html, "defaults").contains("aria-invalid"));
}

#[test]
fn every_policy_and_legacy_override_has_a_picker_on_initial_fine_pointer() {
    let html = render(|| {
        rsx! {
            DateInput { id: "default", label: "Default" }
            for (id, policy) in [
                ("popover", DateInputPresentation::Popover),
                ("sheet", DateInputPresentation::BottomSheet),
                ("native", DateInputPresentation::Native),
                ("adaptive-sheet", DateInputPresentation::AdaptiveBottomSheet),
                ("adaptive-native", DateInputPresentation::AdaptiveNative),
            ] {
                // Every explicit policy must win over every deprecated selector.
                for (suffix, legacy) in [("touch", DateInputNativePicker::Touch), ("always", DateInputNativePicker::Always), ("never", DateInputNativePicker::Never)] {
                    DateInput { id: format!("{id}-{suffix}"), label: "Explicit", presentation: policy, native_picker: legacy }
                }
            }
            DateInput { id: "touch", label: "Touch", native_picker: DateInputNativePicker::Touch }
            DateInput { id: "always", label: "Always", native_picker: DateInputNativePicker::Always }
            DateInput { id: "never", label: "Never", native_picker: DateInputNativePicker::Never }
        }
    });
    for id in ["default", "touch", "never"] {
        assert!(input_tag(&html, id).contains("role=\"combobox\""));
        assert!(input_tag(&html, id).contains("aria-haspopup=\"dialog\""));
    }
    assert!(input_tag(&html, "always").contains("type=\"date\""));
    for suffix in ["touch", "always", "never"] {
        assert!(input_tag(&html, &format!("native-{suffix}")).contains("type=\"date\""));
        let sheet = input_tag(&html, &format!("sheet-{suffix}"));
        assert!(sheet.contains("readonly") && sheet.contains("aria-haspopup=\"dialog\""));
        assert!(!sheet.contains("role=\"combobox\""));
        for policy in ["popover", "adaptive-sheet", "adaptive-native"] {
            let tag = input_tag(&html, &format!("{policy}-{suffix}"));
            assert!(tag.contains("role=\"combobox\""), "{tag}");
            assert!(!tag.contains("readonly"), "{tag}");
        }
    }
}

#[test]
fn field_boolean_defaults_leave_a_populated_date_editable_and_without_clear() {
    let html = render(|| {
        rsx! {
            DateInput { id: "boolean-defaults", label: "Default date", value: "2028-02-29" }
        }
    });
    let input = input_tag(&html, "boolean-defaults");
    for absent in [
        "readonly",
        " disabled",
        "required",
        "aria-disabled",
        "aria-busy",
    ] {
        assert!(!input.contains(absent), "Unexpected {absent}: {input}");
    }
    let label = html
        .split('<')
        .find(|tag| tag.starts_with("label ") && tag.contains("for=\"boolean-defaults\""))
        .expect("Visible label associated with the default date input");
    assert!(label.contains("Default date"), "{label}");
    for absent in [
        "data-label-hidden",
        "astryx-field-label__marker",
        "astryx-spinner",
        "astryx-input-clear-button",
    ] {
        assert!(!html.contains(absent), "Unexpected {absent}: {html}");
    }
}

#[test]
fn field_help_width_and_existing_styling_seams_target_their_rendered_elements() {
    let html = render(|| {
        rsx! {
            DateInput { id: "seams", label: "Departure", description: "Choose departure day",
                label_tooltip: "The first day away", width: Some(320.into()),
                class: "container-probe", style: "margin-top:7px;",
                control_class: "control-probe", control_style: "letter-spacing:2px;" }
        }
    });
    let container = html
        .split('<')
        .find(|tag| tag.contains("container-probe"))
        .expect("DateInput container");
    assert!(container.starts_with("div "), "{container}");
    assert!(container.contains("astryx-field astryx-date-input container-probe"));
    assert!(
        container.contains("width:320px;margin-top:7px;"),
        "{container}"
    );
    let input = input_tag(&html, "seams");
    assert!(
        input.contains("aria-describedby=\"seams-description\""),
        "{input}"
    );
    assert!(html.contains("id=\"seams-description\""));
    assert!(html.contains("Choose departure day"));
    assert!(html.contains("aria-label=\"About Departure\""));
    assert!(html.contains("The first day away"));
    // Record the existing Rust contract, not upstream visual-control parity:
    // these seams currently target the semantic input rather than its bordered box.
    assert!(input.contains("astryx-date-input__control control-probe"));
    assert!(input.contains("style=\"letter-spacing:2px;\""));
}

#[test]
fn description_recipe_is_empty_and_associates_helper_after_label() {
    let html = render(|| {
        rsx! {
            DateInput { id: "subscription", label: "Start date",
                description: "Your subscription begins on this date",
                placeholder: "Select a start date" }
        }
    });
    let input = input_tag(&html, "subscription");
    assert!(input.contains("value=\"\""), "{input}");
    assert!(
        input.contains("placeholder=\"Select a start date\""),
        "{input}"
    );
    assert!(
        input.contains("aria-describedby=\"subscription-description\""),
        "{input}"
    );
    assert!(!input.contains("aria-invalid"), "{input}");
    let label = html.find("for=\"subscription\"").expect("Associated label");
    let description = html
        .find("id=\"subscription-description\"")
        .expect("Associated helper");
    let control = html.find("id=\"subscription\"").expect("Date input");
    assert!(label < description && description < control, "{html}");
    assert!(html.contains("Your subscription begins on this date"));
}

#[test]
fn validation_recipe_associates_all_three_caller_statuses_and_initial_dates() {
    let html = render(|| {
        rsx! {
            for (id, label, value, severity, message) in [
                ("validation-error", "Event date", "2026-01-25", InputStatusType::Error, "This date is already booked"),
                ("validation-warning", "Preferred date", "2026-12-25", InputStatusType::Warning, "This date falls on a holiday"),
                ("validation-success", "Start date", "2026-03-10", InputStatusType::Success, "Date confirmed"),
            ] {
                DateInput { id, label, value, status: FieldStatusInput {
                    status_type: severity, message: Some(message.into()), message_id: None } }
            }
        }
    });
    for (id, value, severity, message) in [
        (
            "validation-error",
            "January 25, 2026",
            "error",
            "This date is already booked",
        ),
        (
            "validation-warning",
            "December 25, 2026",
            "warning",
            "This date falls on a holiday",
        ),
        (
            "validation-success",
            "March 10, 2026",
            "success",
            "Date confirmed",
        ),
    ] {
        let input = input_tag(&html, id);
        assert!(input.contains(&format!("value=\"{value}\"")), "{input}");
        assert!(
            input.contains(&format!("aria-describedby=\"{id}-status\"")),
            "{input}"
        );
        assert_eq!(input.contains("aria-invalid=\"true\""), severity == "error");
        let status = html
            .split('<')
            .find(|part| part.contains(&format!("id=\"{id}-status\"")))
            .expect("Associated status message");
        assert!(status.contains(message), "{status}");
        assert!(status.contains("data-variant=\"attached\""), "{status}");
        assert!(
            status.contains(&format!("data-type=\"{severity}\"")),
            "{status}"
        );
        assert!(html.contains(&format!("data-status=\"{severity}\"")));
    }
}

#[test]
fn committed_format_vocabulary_and_default_are_exact() {
    let html = render(|| {
        rsx! {
            DateInput { id: "default", label: "Default", value: "2028-02-29" }
            for (id, format) in [
                ("date", DateInputFormat::Date),
                ("long", DateInputFormat::DateLong),
                ("weekday", DateInputFormat::DateWeekday),
                ("system", DateInputFormat::SystemDate),
                ("custom", DateInputFormat::Custom(Callback::new(|iso: String| iso.replace('-', "/")))),
            ] {
                DateInput { id, label: "Format", value: "2028-02-29", format }
            }
        }
    });
    for (id, expected) in [
        ("default", "February 29, 2028"),
        ("date", "Feb 29, 2028"),
        ("long", "February 29, 2028"),
        ("weekday", "Tue, Feb 29, 2028"),
        ("system", "2028-02-29"),
        ("custom", "2028/02/29"),
    ] {
        let tag = input_tag(&html, id);
        assert!(tag.contains(&format!("value=\"{expected}\"")), "{tag}");
    }
}
