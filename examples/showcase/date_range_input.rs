use dioxus::prelude::*;

use astryx_dioxus::{
    DateRange, DateRangeInput, DateRangePreset, FieldStatusInput, InputStatusType,
};

fn range(start: &str, end: &str) -> DateRange {
    DateRange {
        start: start.into(),
        end: end.into(),
    }
}

fn preset(label: &str, start: &str, end: &str) -> DateRangePreset {
    DateRangePreset {
        label: label.into(),
        range: range(start, end),
    }
}

#[component]
pub(super) fn DateRangeInputExamples() -> Element {
    let mut is_loading = use_signal(|| false);
    let mut selected = use_signal(|| None::<DateRange>);
    // Fixed report dates keep the same choices on a server-rendered showcase.
    let presets = vec![
        preset("Last 7 days", "2026-06-24", "2026-06-30"),
        preset("Last 14 days", "2026-06-17", "2026-06-30"),
        preset("Last 30 days", "2026-06-01", "2026-06-30"),
        preset("Last 90 days", "2026-04-02", "2026-06-30"),
    ];
    let display = selected().map_or_else(
        || "No range selected".to_owned(),
        |range| format!("{} to {}", range.start, range.end),
    );
    rsx! {
        section { id: "date-range-input-examples",
            h2 { "Date Range Input" }
            DateRangeInput { label: "Date range", value: selected(), is_loading: is_loading(),
                presets: vec![presets[0].clone(), presets[2].clone()],
                width: Some(400.into()), on_change: move |next| selected.set(next),
            }
            button { id: "date-range-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            output { id: "date-range-value", "{display}" }
            DateRangeInputWithPresets { presets }
            h3 { "Date Range Input — Validation" }
            ValidationRange { label: "Booking period", start: "2026-01-01", end: "2026-01-31",
                severity: InputStatusType::Error, message: "Selected dates are no longer available" }
            ValidationRange { label: "Preferred period", start: "2026-06-01", end: "2026-06-30",
                severity: InputStatusType::Warning, message: "High demand — limited availability" }
            ValidationRange { label: "Confirmed period", start: "2026-03-01", end: "2026-03-31",
                severity: InputStatusType::Success, message: "Dates confirmed and available" }
        }
    }
}

#[component]
fn DateRangeInputWithPresets(presets: Vec<DateRangePreset>) -> Element {
    let mut selected = use_signal(|| None::<DateRange>);
    let summary = selected().map_or_else(
        || "No range selected".to_owned(),
        |range| format!("{} → {}", range.start, range.end),
    );
    rsx! {
        h3 { "Date Range Input — With Presets" }
        output { "{summary}" }
        DateRangeInput { label: "Report period", description: "Use a preset or pick a custom range",
            value: selected(), presets, width: Some(400.into()), on_change: move |next| selected.set(next),
        }
    }
}

#[component]
fn ValidationRange(
    label: &'static str,
    start: &'static str,
    end: &'static str,
    severity: InputStatusType,
    message: &'static str,
) -> Element {
    let mut selected = use_signal(|| Some(range(start, end)));
    let status = FieldStatusInput {
        status_type: severity,
        message: Some(message.into()),
        message_id: None,
    };
    rsx! {
        DateRangeInput { label, value: selected(), status, width: Some(400.into()), on_change: move |next| selected.set(next) }
    }
}
