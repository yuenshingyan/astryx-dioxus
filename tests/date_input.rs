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
    let id = format!("id=\"{id}\"");
    html.split('<')
        .filter_map(|part| part.split_once('>'))
        .map(|(tag, _)| tag)
        .find(|tag| tag.starts_with("input ") && tag.contains(&id))
        .unwrap_or_else(|| panic!("Missing input {id}: {html}"))
}

#[test]
fn explicit_presentation_wins_and_predicates_disallow_native() {
    let html = render(|| {
        rsx! {
            DateInput { id: "preferred", label: "Preferred", native_picker: DateInputNativePicker::Always,
                presentation: DateInputPresentation::Popover }
            DateInput { id: "legacy", label: "Legacy", native_picker: DateInputNativePicker::Always }
            DateInput { id: "adaptive", label: "Adaptive" }
            DateInput { id: "sheet", label: "Sheet", presentation: DateInputPresentation::BottomSheet }
            DateInput { id: "restricted", label: "Restricted", presentation: DateInputPresentation::Native,
                date_constraints: vec![Callback::new(|_: String| true)] }
        }
    });
    for id in ["preferred", "adaptive", "restricted"] {
        let tag = input_tag(&html, id);
        assert!(tag.contains("role=\"combobox\""), "{tag}");
        assert!(tag.contains("aria-haspopup=\"dialog\""), "{tag}");
    }
    assert!(input_tag(&html, "legacy").contains("type=\"date\""));
    let sheet = input_tag(&html, "sheet");
    assert!(sheet.contains("readonly"), "{sheet}");
    assert!(!sheet.contains("role=\"combobox\""), "{sheet}");
}

#[test]
fn size_status_and_disabled_attributes_belong_to_the_field_and_input() {
    let html = render(|| {
        rsx! {
            DateInput { id: "requested", label: "Requested", size: ElementSize::Small,
                is_disabled: true, is_loading: true, has_clear: true, value: "2028-02-29",
                is_label_hidden: true, disabled_message: "Approval required",
                description: "Choose a date", described_by: "extra-help", "aria-describedby": "caller-help",
                "aria-label": "Requested date", "data-probe": "semantic-input",
                status_variant: FieldStatusPlacement::Detached,
                status: FieldStatusInput { status_type: InputStatusType::Error,
                    message: Some("Unavailable".into()), message_id: None } }
            DateInput { label: "Default" }
            DateInput { label: "Large", size: ElementSize::Large }
        }
    });
    for marker in [
        "data-size=\"sm\"",
        "data-size=\"md\"",
        "data-size=\"lg\"",
        "data-variant=\"detached\"",
        "Approval required",
    ] {
        assert!(html.contains(marker), "{marker}: {html}");
    }
    let input = input_tag(&html, "requested");
    for marker in [
        "aria-disabled=\"true\"",
        "aria-busy=\"true\"",
        "aria-invalid=\"true\"",
        "readonly",
        "aria-label=\"Requested date\"",
        "data-probe=\"semantic-input\"",
        "requested-description requested-status",
        "extra-help caller-help",
    ] {
        assert!(input.contains(marker), "{marker}: {input}");
    }
    assert!(!input.contains(" disabled"), "{input}");
    assert!(!html.contains("Clear Requested"), "{html}");
}

#[test]
fn formats_committed_text_but_submits_the_iso_date_to_the_named_form() {
    let html = render(|| {
        rsx! {
            DateInput { id: "booking", label: "Booking", value: "2028-02-29", format: DateInputFormat::DateWeekday,
                name: "arrival", form: "reservation" }
            DateInput { id: "iso", label: "ISO", value: "2028-02-29", format: DateInputFormat::SystemDate }
            DateInput { id: "os-date", label: "Platform picker", value: "2028-02-29",
                format: DateInputFormat::DateLong, presentation: DateInputPresentation::Native }
        }
    });
    let booking = input_tag(&html, "booking");
    assert!(booking.contains("value=\"Tue, Feb 29, 2028\""), "{booking}");
    assert!(!booking.contains("name=\"arrival\""), "{booking}");
    let hidden = html
        .split('<')
        .find(|tag| tag.starts_with("input ") && tag.contains("type=\"hidden\""))
        .unwrap_or_else(|| panic!("Missing ISO form control: {html}"));
    for marker in [
        "name=\"arrival\"",
        "form=\"reservation\"",
        "value=\"2028-02-29\"",
    ] {
        assert!(hidden.contains(marker), "{marker}: {hidden}");
    }
    assert!(input_tag(&html, "iso").contains("value=\"2028-02-29\""));
    let native = input_tag(&html, "os-date");
    assert!(
        native.contains("type=\"date\"") && native.contains("value=\"2028-02-29\""),
        "{native}"
    );
    assert!(
        html.contains(
            "class=\"astryx-date-input__native-display\" aria-hidden=\"true\">February 29, 2028"
        ),
        "{html}"
    );
}
