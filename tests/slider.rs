use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    FieldStatusInput, InputStatusType, Slider, SliderMark, SliderOrientation, SliderRange,
    SliderValueDisplay, SliderWithOptions,
};

#[path = "../examples/showcase/slider.rs"]
mod showcase;

use showcase::SliderExamples;

fn tags<'a>(html: &'a str, element: &'static str) -> impl Iterator<Item = &'a str> {
    html.split('<').filter_map(move |tag| {
        let tag = tag.strip_prefix(element)?.strip_prefix(' ')?;
        tag.split_once('>').map(|(attributes, _)| attributes)
    })
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.split_once(&format!(" {name}=\""))
        .or_else(|| {
            tag.strip_prefix(&format!("{name}=\""))
                .map(|rest| ("", rest))
        })?
        .1
        .split_once('"')
        .map(|(value, _)| value)
}

#[test]
fn single_slider_defaults_to_horizontal_and_tooltip() {
    let html = render_element(rsx! { Slider { label: "Gain", value: 37.0 } });
    let input = tags(&html, "input").next().unwrap();
    for (name, value) in [
        ("type", "range"),
        ("aria-valuenow", "37"),
        ("aria-valuemin", "0"),
        ("aria-valuemax", "100"),
        ("aria-orientation", "horizontal"),
    ] {
        assert_eq!(attribute(input, name), Some(value), "{html}");
    }
    assert_eq!(attribute(input, "aria-disabled"), None);
    assert_eq!(attribute(input, "aria-describedby"), None);
    assert_eq!(
        attribute(input, "id"),
        attribute(tags(&html, "label").next().unwrap(), "for")
    );
    assert!(html.contains("data-step=\"1\""));
    assert!(html.contains("astryx-slider__bubble\">37</span>"));
}

#[test]
fn range_renders_two_named_thumbs_with_constrained_bounds_and_form_values() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SliderRange { label: "Band", value: [25.0, 75.0], html_name: "band", step: 5.0,
                min_steps_between_thumbs: 2, orientation: SliderOrientation::Vertical,
                value_display: SliderValueDisplay::None, format_value: |value: f64| format!("{value} Hz"),
                marks: vec![SliderMark { value: 30.0, label: None }, SliderMark { value: 95.0, label: Some("High".into()) }],
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let group = tags(&html, "div")
        .find(|tag| attribute(tag, "role") == Some("group"))
        .unwrap();
    let label = tags(&html, "span")
        .find(|tag| {
            attribute(tag, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "astryx-field-label")
            })
        })
        .unwrap();
    assert_eq!(attribute(group, "aria-labelledby"), attribute(label, "id"));
    assert!(attribute(label, "id").is_some());
    let (hidden, ranges): (Vec<_>, Vec<_>) =
        tags(&html, "input").partition(|tag| attribute(tag, "type") == Some("hidden"));
    assert_eq!(hidden.len(), 2);
    assert_eq!(ranges.len(), 2);
    for (input, value) in hidden.into_iter().zip(["25", "75"]) {
        assert_eq!(attribute(input, "name"), Some("band"));
        assert_eq!(attribute(input, "value"), Some(value));
    }
    for (thumb, (name, min, max, text)) in ranges.into_iter().zip([
        ("Minimum value", "0", "65", "25 Hz"),
        ("Maximum value", "35", "100", "75 Hz"),
    ]) {
        assert_eq!(attribute(thumb, "aria-label"), Some(name));
        assert_eq!(attribute(thumb, "aria-valuemin"), Some(min));
        assert_eq!(attribute(thumb, "aria-valuemax"), Some(max));
        assert_eq!(attribute(thumb, "aria-valuetext"), Some(text));
        assert_eq!(attribute(thumb, "aria-orientation"), Some("vertical"));
        assert_eq!(attribute(thumb, "name"), None);
    }
    assert_eq!(html.matches("data-filled=\"true\"").count(), 1);
    assert_eq!(html.matches("astryx-slider__mark-label\"").count(), 1);
    assert!(!html.contains("astryx-slider__bubble"));
    assert!(!html.contains("astryx-slider__value\""));
}

#[test]
fn field_options_associate_help_status_and_disabled_reason() {
    let html = render_element(rsx! {
        SliderWithOptions { label: "Rate", value: 45.0, is_required: true,
            is_label_hidden: true, is_disabled: true, html_name: "rate", description: "Playback rate",
            disabled_message: "Rate is locked", label_tooltip: "How rate works",
            status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Outside plan".into()), message_id: Some("rate-status".into()) },
        }
    });
    let inputs: Vec<_> = tags(&html, "input").collect();
    assert_eq!(inputs.len(), 1, "{html}");
    let input = inputs[0];
    assert_eq!(attribute(input, "aria-disabled"), Some("true"));
    assert!(!input.split_whitespace().any(|part| part == "disabled"));
    assert_eq!(attribute(input, "aria-invalid"), Some("true"));
    let described_by = attribute(input, "aria-describedby").unwrap();
    let ids: Vec<_> = described_by.split_whitespace().collect();
    assert_eq!(ids.len(), 4, "{html}");
    assert!(ids.contains(&"rate-status"));
    for id in ids {
        assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
    }
    for text in [
        "data-label-hidden=\"true\"",
        "aria-label=\"About Rate\"",
        "Playback rate",
        "Outside plan",
        "Rate is locked",
        "Required",
    ] {
        assert!(html.contains(text), "{text} missing: {html}");
    }
}

#[test]
fn status_only_does_not_reference_a_missing_message() {
    for (kind, status) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        let html = render_element(rsx! {
            SliderWithOptions { label: "Level", value: 50.0, is_optional: true,
                status: FieldStatusInput { status_type: kind, message: None, message_id: None },
            }
        });
        assert!(
            html.contains(&format!("data-status=\"{status}\"")),
            "{html}"
        );
        assert!(html.contains("Optional"));
        let input = tags(&html, "input").next().unwrap();
        assert_eq!(
            attribute(input, "aria-invalid"),
            (status == "error").then_some("true")
        );
        assert_eq!(attribute(input, "aria-describedby"), None);
    }
}

#[test]
fn showcase_includes_the_named_templates() {
    let html = render_element(rsx! { SliderExamples {} });
    for text in [
        "<h2>Slider</h2>",
        "Slider — Formatted Value",
        "aria-valuetext=\"72°F\"",
        "Slider — Range",
        "Price range",
        "Slider — With Marks",
        "data-mark-value=\"75\"",
        "Slider — Validation States",
        "CPU usage is critically high",
        "Memory usage is moderate",
        "Disk usage is healthy",
    ] {
        assert!(html.contains(text), "{text} missing: {html}");
    }
}
