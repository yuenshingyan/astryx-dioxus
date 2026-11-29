use dioxus::prelude::*;

use astryx_dioxus::{
    ElementSize, FieldStatusInput, FormLayout, FormOptionality, InputGroup, InputStatusType,
    InternationalizationProvider, TimeInput, TimeInputHourFormat, TimeInputNativePicker,
    TimeInputPresentation,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn input_tag<'a>(html: &'a str, id: &str) -> &'a str {
    let id = format!(" id=\"{id}\"");
    html.split('<')
        .filter_map(|part| part.split_once('>'))
        .map(|(tag, _)| tag)
        .find(|tag| tag.starts_with("input ") && tag.contains(&id))
        .unwrap_or_else(|| panic!("Missing input {id}: {html}"))
}

#[test]
fn legacy_selector_and_explicit_presentation_target_the_semantic_input() {
    let html = render(|| {
        rsx! {
            TimeInput { id: "default", label: "Adaptive" }
            TimeInput { id: "always", label: "Native", native_picker: TimeInputNativePicker::Always,
                has_seconds: true, increment: 15.0, value: "12:30:45" }
            TimeInput { id: "override", label: "Typed", native_picker: TimeInputNativePicker::Always,
                presentation: TimeInputPresentation::Popover, "data-probe": "focused-control" }
            TimeInput { id: "never", label: "Typed only", native_picker: TimeInputNativePicker::Never }
        }
    });
    for id in ["default", "override", "never"] {
        assert!(input_tag(&html, id).contains("type=\"text\""), "{html}");
    }
    let native = input_tag(&html, "always");
    for expected in ["type=\"time\"", "step=\"1\"", "value=\"12:30:45\""] {
        assert!(native.contains(expected), "{native}");
    }
    assert!(input_tag(&html, "override").contains("data-probe=\"focused-control\""));
}

#[test]
fn locale_preference_formats_closed_values_while_form_posts_iso() {
    let html = render(|| {
        rsx! {
            InternationalizationProvider { locale: "en-US-u-hc-h23",
                TimeInput { id: "preferred", label: "Starts at", value: "14:30" }
                TimeInput { id: "fixed", label: "Ends at", value: "14:30", html_name: "end",
                    form: "reservation", hour_format: TimeInputHourFormat::TwelveHour }
            }
        }
    });
    assert!(input_tag(&html, "preferred").contains("value=\"14:30\""));
    let fixed = input_tag(&html, "fixed");
    assert!(fixed.contains("value=\"2:30 PM\""), "{fixed}");
    assert!(!fixed.contains("name="), "{fixed}");
    let hidden = html
        .split('<')
        .find(|tag| tag.starts_with("input ") && tag.contains("type=\"hidden\""));
    let hidden = hidden.unwrap_or_else(|| panic!("Missing submitted time: {html}"));
    for expected in ["form=\"reservation\"", "name=\"end\"", "value=\"14:30\""] {
        assert!(hidden.contains(expected), "{hidden}");
    }
}

#[test]
fn grouped_disabled_and_status_states_keep_the_time_input_addressable() {
    let html = render(|| {
        rsx! {
            FormLayout { default_optionality: FormOptionality::Required,
                InputGroup { label: "Schedule", size: ElementSize::Large, is_disabled: true,
                    TimeInput { id: "start", label: "Start", value: "14:30", is_optional: true,
                        has_clear: true, description: "Local time", disabled_message: "Set by schedule",
                        "aria-describedby": "utc-help", "aria-labelledby": "tz-label" }
                }
                TimeInput { id: "finish", label: "Finish", size: ElementSize::Small, is_label_hidden: true,
                    is_loading: true, has_status_tooltip: true,
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("Pick a later time".into()), message_id: None } }
            }
        }
    });
    let start = input_tag(&html, "start");
    for expected in [
        "readonly",
        "aria-disabled=\"true\"",
        "aria-labelledby=\"start-label tz-label\"",
        "utc-help",
    ] {
        assert!(start.contains(expected), "{start}");
    }
    assert!(
        !start.contains(" required") && !start.contains("aria-required"),
        "{start}"
    );
    assert!(!html.contains("Clear Start"), "{html}");
    let finish = input_tag(&html, "finish");
    for expected in [
        "aria-required=\"true\"",
        "aria-busy=\"true\"",
        "aria-invalid=\"true\"",
        "aria-describedby=\"finish-status\"",
    ] {
        assert!(finish.contains(expected), "{finish}");
    }
    for expected in [
        "data-size=\"lg\"",
        "data-size=\"sm\"",
        "Set by schedule",
        "role=\"tooltip\"",
        "Pick a later time",
    ] {
        assert!(html.contains(expected), "{html}");
    }
}
