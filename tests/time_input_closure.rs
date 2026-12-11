use dioxus::prelude::*;

use astryx_dioxus::{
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
fn explicit_presentations_override_every_legacy_selector() {
    let html = render(|| {
        rsx! {
            for (index, picker) in [TimeInputNativePicker::Touch, TimeInputNativePicker::Always,
                TimeInputNativePicker::Never].into_iter().enumerate() {
                TimeInput { id: "text-{index}", label: "Typed", native_picker: picker,
                    presentation: TimeInputPresentation::TextInput }
                TimeInput { id: "alias-{index}", label: "Alias", native_picker: picker,
                    presentation: TimeInputPresentation::Popover }
                TimeInput { id: "native-{index}", label: "Native", native_picker: picker,
                    presentation: TimeInputPresentation::Native, has_seconds: true,
                    increment: 15.0, value: "14:30:45" }
            }
            TimeInput { id: "adaptive", label: "Adaptive",
                presentation: TimeInputPresentation::AdaptiveNative }
        }
    });
    for index in 0..3 {
        for prefix in ["text", "alias"] {
            let tag = input_tag(&html, &format!("{prefix}-{index}"));
            assert!(tag.contains("type=\"text\""), "{tag}");
        }
        let tag = input_tag(&html, &format!("native-{index}"));
        for expected in ["type=\"time\"", "step=\"1\"", "value=\"14:30:45\""] {
            assert!(tag.contains(expected), "{tag}");
        }
    }
    assert!(input_tag(&html, "adaptive").contains("type=\"text\""));
    assert!(!html.contains("role=\"dialog\""), "{html}");
}

#[test]
fn provider_hour_cycle_preferences_and_fixed_formats_control_closed_text() {
    let html = render(|| {
        rsx! {
            InternationalizationProvider { locale: "en-GB-u-hc-h12",
                TimeInput { id: "prefer-12", label: "Preference", value: "14:30" }
                TimeInput { id: "fixed-24", label: "Fixed", value: "14:30",
                    hour_format: TimeInputHourFormat::TwentyFourHour }
                TimeInput { id: "native-24", label: "Native", value: "14:30",
                    presentation: TimeInputPresentation::Native,
                    hour_format: TimeInputHourFormat::TwentyFourHour }
            }
            InternationalizationProvider { locale: "en-US-u-hc-h23",
                TimeInput { id: "prefer-24", label: "Preference", value: "14:30" }
                TimeInput { id: "fixed-12", label: "Fixed", value: "14:30",
                    hour_format: TimeInputHourFormat::TwelveHour }
                TimeInput { id: "native-12", label: "Native", value: "14:30",
                    presentation: TimeInputPresentation::Native,
                    hour_format: TimeInputHourFormat::TwelveHour }
            }
        }
    });
    for (id, expected) in [
        ("prefer-12", "2:30 PM"),
        ("fixed-24", "14:30"),
        ("prefer-24", "14:30"),
        ("fixed-12", "2:30 PM"),
        ("native-24", "14:30"),
        ("native-12", "14:30"),
    ] {
        let tag = input_tag(&html, id);
        assert!(tag.contains(&format!("value=\"{expected}\"")), "{tag}");
    }
    assert_eq!(
        html.matches("class=\"astryx-time-input__overlay\"").count(),
        2
    );
    assert!(html.contains(">14:30</span>"), "{html}");
    assert!(html.contains(">2:30 PM</span>"), "{html}");
}
