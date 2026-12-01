use dioxus::prelude::*;

use astryx_dioxus::{
    FieldStatusInput, InputStatusType, Slider, SliderMark, SliderOrientation, SliderRange,
    SliderValueDisplay, SliderWithOptions,
};

#[component]
pub(super) fn SliderExamples() -> Element {
    let mut volume = use_signal(|| 50.0);
    let mut committed_volume = use_signal(|| 50.0);
    let mut brightness = use_signal(|| 25.0);
    let mut bounds = use_signal(|| [20.0, 80.0]);
    rsx! {
        section { id: "slider-examples",
            h2 { "Slider" }
            SliderShowcase {}
            SliderFormattedValue {}
            SliderRangeSlider {}
            SliderWithMarks {}
            SliderWithStatus {}
            form {
                Slider { label: "Volume", value: volume(), html_name: "volume",
                    value_display: SliderValueDisplay::Text, format_value: |value: f64| format!("{value}%"),
                    width: Some(300.into()), marks: volume_marks(),
                    on_change: move |value| volume.set(value),
                    on_change_end: move |value| committed_volume.set(value),
                }
                span { id: "slider-volume-commit", hidden: true, "{committed_volume}" }
                Slider { label: "Brightness", value: brightness(), orientation: SliderOrientation::Vertical,
                    step: 5.0, marks: vec![SliderMark { value: 0.0, label: None }, SliderMark { value: 100.0, label: None }], on_change: move |value| brightness.set(value) }
                Slider { label: "Fixed volume", value: 30.0 }
                Slider { label: "Unavailable volume", value: 40.0, html_name: "unavailable", is_disabled: true }
                SliderWithOptions { label: "Locked volume", value: 40.0, html_name: "locked", is_disabled: true,
                    disabled_message: "Volume is locked while sharing your screen.", width: Some(300.into()),
                }
                SliderRange { label: "Bounds with minimum gap", value: bounds(), html_name: "bounds",
                    min_steps_between_thumbs: 2, step: 5.0, value_display: SliderValueDisplay::None,
                    width: Some(300.into()), on_change: move |next| bounds.set(next),
                }
            }
        }
    }
}

#[component]
fn SliderShowcase() -> Element {
    let mut value = use_signal(|| 50.0);
    rsx! { Slider { label: "Volume", value: value(), width: Some(300.into()), on_change: move |next| value.set(next) } }
}

#[component]
fn SliderFormattedValue() -> Element {
    let mut value = use_signal(|| 72.0);
    rsx! {
        h3 { "Slider — Formatted Value" }
        Slider { label: "Temperature", value: value(), width: Some(300.into()), min: 60.0, max: 90.0,
            value_display: SliderValueDisplay::Text, format_value: |value: f64| format!("{value}°F"),
            on_change: move |next| value.set(next),
        }
    }
}

#[component]
fn SliderRangeSlider() -> Element {
    let mut bounds = use_signal(|| [20.0, 80.0]);
    rsx! {
        h3 { "Slider — Range" }
        SliderRange { label: "Price range", value: bounds(), width: Some(300.into()), on_change: move |next| bounds.set(next) }
    }
}

#[component]
fn SliderWithMarks() -> Element {
    let mut value = use_signal(|| 50.0);
    rsx! {
        h3 { "Slider — With Marks" }
        Slider { label: "Volume", value: value(), width: Some(300.into()), marks: volume_marks(), on_change: move |next| value.set(next) }
    }
}

fn volume_marks() -> Vec<SliderMark> {
    [0, 25, 50, 75, 100]
        .into_iter()
        .map(|value| SliderMark {
            value: f64::from(value),
            label: Some(value.to_string()),
        })
        .collect()
}

#[component]
fn SliderWithStatus() -> Element {
    let mut cpu = use_signal(|| 95.0);
    let mut memory = use_signal(|| 50.0);
    let mut disk = use_signal(|| 75.0);
    rsx! {
        h3 { "Slider — Validation States" }
        div { style: "display:grid;gap:var(--spacing-6);inline-size:300px;max-inline-size:100%",
            SliderWithOptions { label: "CPU Usage", value: cpu(), status: validation(InputStatusType::Error, "CPU usage is critically high"), on_change: move |next| cpu.set(next) }
            SliderWithOptions { label: "Memory", value: memory(), status: validation(InputStatusType::Warning, "Memory usage is moderate"), on_change: move |next| memory.set(next) }
            SliderWithOptions { label: "Disk", value: disk(), status: validation(InputStatusType::Success, "Disk usage is healthy"), on_change: move |next| disk.set(next) }
        }
    }
}

fn validation(status_type: InputStatusType, message: &str) -> FieldStatusInput {
    FieldStatusInput {
        status_type,
        message: Some(message.into()),
        message_id: None,
    }
}
