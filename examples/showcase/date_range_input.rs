use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;

use astryx_dioxus::{
    DateRange, DateRangeInput, DateRangePreset, DateRangeStatusVariant, FieldStatusInput,
    InputStatusType,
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
            h2 { "DateRangeInput" }
            DateRangeInput { label: "Date range", value: selected(), is_loading: is_loading(),
                presets: vec![presets[0].clone(), presets[2].clone()],
                width: Some(400.into()), on_change: move |next| selected.set(next),
            }
            button { id: "date-range-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            output { id: "date-range-value", "{display}" }
            DateRangeInputWithPresets { presets }
            h3 { "DateRangeInput — Validation" }
            ValidationRange { label: "Booking period", start: "2026-01-01", end: "2026-01-31",
                severity: InputStatusType::Error, message: "Selected dates are no longer available" }
            ValidationRange { label: "Preferred period", start: "2026-06-01", end: "2026-06-30",
                severity: InputStatusType::Warning, message: "High demand — limited availability" }
            ValidationRange { label: "Confirmed period", start: "2026-03-01", end: "2026-03-31",
                severity: InputStatusType::Success, message: "Dates confirmed and available" }
            DateRangeInputInteractionExample {}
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
        h3 { "DateRangeInput — With Presets" }
        output { "{summary}" }
        DateRangeInput { label: "Report period", description: "Use a preset or pick a custom range",
            value: selected(), presets, width: Some(400.into()), on_change: move |next| selected.set(next),
        }
    }
}

#[component]
fn DateRangeInputInteractionExample() -> Element {
    let mut requested = use_signal(|| None::<DateRange>);
    let mut completion = use_signal(|| None::<document::Eval>);
    let mut click_count = use_signal(|| 0);
    let mut raw_click_count = use_signal(|| 0);
    let mut has_mounted = use_signal(|| false);
    use_drop(move || {
        if let Some(eval) = *completion.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        details { id: "date-range-interaction-example",
            summary { "DateRangeInput — Constraints and pending changes" }
            DateRangeInput { id: "date-range-constrained", label: "Report preview", "data-preview-trigger": "true",
                value: range("2026-06-01", "2026-06-30"), min: "2026-06-01", max: "2026-06-30",
                min_range_span: 2, max_range_span: 7, number_of_months: 1, week_starts_on: "mon",
                date_constraints: vec![Callback::new(|day: String| day != "2026-06-15")],
                presets: vec![
                    preset("Allowed week", "2026-06-16", "2026-06-22"),
                    preset("Too short", "2026-06-16", "2026-06-16"),
                    preset("Too long", "2026-06-16", "2026-06-23"),
                    preset("Blocked endpoint", "2026-06-15", "2026-06-16"),
                    preset("Outside bounds", "2026-06-30", "2026-07-01"),
                ],
                on_change: move |next| requested.set(next),
                change_action: move |next| -> Pin<Box<dyn Future<Output = ()>>> {
                    let was_reported = *requested.peek() == next;
                    Box::pin(async move {
                        if was_reported {
                            let eval = document::eval("return await dioxus.recv();");
                            completion.set(Some(eval));
                            let _ = eval.await;
                            completion.set(None);
                        }
                    })
                },
                onclick: move |event: MouseEvent| {
                    event.prevent_default();
                    click_count += 1;
                },
                attributes: vec![onclick(move |_| raw_click_count += 1), onmounted(move |_| has_mounted.set(true))],
            }
            output { id: "date-range-trigger-clicks", "{click_count}/{raw_click_count}" }
            output { id: "date-range-trigger-mounted", "{has_mounted}" }
            button { id: "date-range-finish-preview", r#type: "button", disabled: completion().is_none(),
                onclick: move |_| { if let Some(eval) = *completion.peek() { let _ = eval.send(()); } },
                "Keep the saved range"
            }
            DateRangeInput { id: "date-range-disabled", label: "Locked report", is_disabled: true,
                disabled_message: "You need permission to edit this report",
                status_variant: DateRangeStatusVariant::Tooltip,
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Report data may be stale".into()), message_id: None },
                on_change: move |_| {},
            }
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
