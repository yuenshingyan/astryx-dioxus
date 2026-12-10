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
