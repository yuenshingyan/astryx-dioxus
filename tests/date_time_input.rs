use dioxus::prelude::*;

use astryx_dioxus::{DateTimeInput, ElementSize, FormLayout, FormOptionality};

#[test]
fn disabled_segments_keep_the_combined_contract_and_describe_the_reason() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            FormLayout { default_optionality: FormOptionality::Required,
                DateTimeInput {
                    id: "appointment", label: "Appointment", html_name: "schedule",
                    value: "2026-03-10T14:30:45", min: "2026-03-10T12:30:00", has_seconds: true,
                    has_clear: true, is_disabled: true, disabled_message: "Already published",
                    size: ElementSize::Small, control_class: "schedule-row", control_style: "gap:0",
                    "aria-label": "Appointment date", "data-probe": "date-only",
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let tags = html.split('<').filter_map(|part| part.split_once('>'));
    let input = |kind: &str| {
        let kind = format!("type=\"{kind}\"");
        tags.clone()
            .map(|(tag, _)| tag)
            .find(|tag| tag.starts_with("input ") && tag.contains(&kind))
            .unwrap_or_else(|| panic!("Missing {kind}: {html}"))
    };
    let date = input("date");
    let time = input("time");
    for tag in [date, time] {
        for attr in ["readonly", "required", "aria-disabled=\"true\""] {
            assert!(tag.contains(attr), "{tag}");
        }
        assert!(!tag.contains(" disabled"), "{tag}");
        assert!(!tag.contains("tabindex=\"-1\""), "{tag}");
        assert!(!tag.contains("schedule-row"), "{tag}");
        let described_by = tag
            .split("aria-describedby=\"")
            .nth(1)
            .and_then(|tail| tail.split('"').next())
            .unwrap_or_else(|| panic!("Missing disabled description: {tag}"));
        assert!(
            described_by.split_ascii_whitespace().any(|id| {
                html.contains(&format!("id=\"{id}\"")) && id.ends_with("-disabled-reason-tooltip")
            }),
            "{tag}"
        );
    }
    for attr in [
        "id=\"appointment\"",
        "aria-label=\"Appointment date\"",
        "data-probe=\"date-only\"",
        "min=\"2026-03-10\"",
    ] {
        assert!(date.contains(attr), "{date}");
    }
    for attr in [
        "aria-label=\"Appointment time\"",
        "value=\"14:30:45\"",
        "min=\"12:30:00\"",
        "step=\"1\"",
    ] {
        assert!(time.contains(attr), "{time}");
    }
    assert!(!time.contains("data-probe"));
    assert!(!date.contains("gap:0"));
    assert!(!time.contains("gap:0"));
    let hidden = input("hidden");
    assert!(hidden.contains("name=\"schedule\""));
    assert!(hidden.contains("value=\"2026-03-10T14:30:45\""));
    assert!(hidden.contains(" disabled"));
    assert!(html.contains("astryx-date-time-input__segments schedule-row"));
    assert!(html.contains("style=\"gap:0\""));
    assert!(html.contains("data-size=\"sm\""));
    assert!(html.contains("role=\"tooltip\""));
    assert!(html.contains("Already published"));
    assert!(!html.contains("Clear Appointment"));
}
