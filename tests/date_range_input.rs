use dioxus::prelude::*;

use astryx_dioxus::{
    DateRange, DateRangeInput, DateRangeStatusVariant, DateRangeWeekStart, ElementSize,
    FieldStatusInput, InputStatusType,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn span_limits_do_not_mark_committed_ranges_invalid() {
    fn reject_change(_: Option<DateRange>) {
        panic!("render must not change the committed range");
    }

    let html = render(|| {
        rsx! {
            DateRangeInput {
                label: "Short committed range",
                value: DateRange { start: "2026-04-10".into(), end: "2026-04-11".into() },
                min_range_span: 3,
                on_change: reject_change,
            }
            DateRangeInput {
                label: "Long committed range",
                value: DateRange { start: "2026-05-10".into(), end: "2026-05-18".into() },
                max_range_span: 7,
                on_change: reject_change,
            }
        }
    });

    assert!(!html.contains("<input "), "{html}");
    for range in ["2026-04-10 – 2026-04-11", "2026-05-10 – 2026-05-18"] {
        assert!(html.contains(range), "{html}");
    }
    assert_eq!(
        html.matches("aria-haspopup=\"dialog\"").count(),
        2,
        "{html}"
    );
    assert!(!html.contains("aria-invalid"), "{html}");
    assert!(!html.contains("Choose a range within"), "{html}");
}

#[test]
fn week_start_matches_numeric_and_short_day_names() {
    for (index, day) in ["sun", "mon", "tue", "wed", "thu", "fri", "sat"]
        .into_iter()
        .enumerate()
    {
        assert!(DateRangeWeekStart::from(index as u8) == DateRangeWeekStart::from(day));
    }
    assert!(DateRangeWeekStart::default() == DateRangeWeekStart::from("SUN"));
}

#[test]
fn forwards_base_props_to_the_trigger_and_keeps_its_semantics() {
    let html = render(|| {
        rsx! {
            DateRangeInput { id: "range-trigger", label: "Dates", class: "trigger-class",
                "data-probe": "trigger", name: "report", title: "Caller title",
                "aria-label": "Custom name", "aria-describedby": "caller-description",
                disabled: true, r#type: "submit", "aria-expanded": "true",
                container_class: "field-class", container_style: "margin:1px", width: Some(240.into()),
                control_class: "box-class", control_style: "padding:1px", on_change: |_| {},
            }
        }
    });
    let trigger = html
        .split('<')
        .find(|tag| tag.starts_with("button ") && tag.contains("range-trigger"))
        .and_then(|tag| tag.split_once('>').map(|(attributes, _)| attributes))
        .unwrap_or_default();
    for attribute in [
        "trigger-class",
        "data-probe=\"trigger\"",
        "name=\"report\"",
        "title=\"Caller title\"",
        "aria-label=\"Custom name\"",
        "aria-describedby=\"caller-description\"",
        "type=\"button\"",
        "aria-expanded=\"false\"",
        "aria-haspopup=\"dialog\"",
    ] {
        assert!(trigger.contains(attribute), "{attribute}: {html}");
    }
    for attribute in [
        "field-class",
        "box-class",
        "disabled",
        "submit",
        "aria-controls",
    ] {
        assert!(!trigger.contains(attribute), "{attribute}: {html}");
    }
    assert!(html.contains("width:240px;margin:1px"), "{html}");
    assert!(html.contains("astryx-date-range-input box-class"), "{html}");
    assert!(html.contains("padding:1px"), "{html}");
}

#[test]
fn renders_size_and_status_modes_with_a_focusable_severity_tooltip() {
    let html = render(|| {
        rsx! {
            DateRangeInput { label: "Default", on_change: |_| {} }
            DateRangeInput { label: "Locked", is_disabled: true, disabled_message: "Approval needed",
                value: DateRange { start: "2026-06-01".into(), end: "2026-06-02".into() },
                size: ElementSize::Small, status_variant: DateRangeStatusVariant::Tooltip,
                status: FieldStatusInput { status_type: InputStatusType::Error,
                    message: Some("Invalid range".into()), message_id: None }, on_change: |_| {} }
            DateRangeInput { label: "Confirmed", size: ElementSize::Large,
                status_variant: DateRangeStatusVariant::Detached,
                status: FieldStatusInput { status_type: InputStatusType::Success,
                    message: Some("Confirmed dates".into()), message_id: None }, on_change: |_| {} }
        }
    });
    for attribute in [
        "data-size=\"md\"",
        "data-size=\"sm\"",
        "data-size=\"lg\"",
        "data-status=\"error\"",
        "data-status=\"success\"",
        "aria-invalid=\"true\"",
        "aria-disabled=\"true\"",
        "aria-label=\"Error\"",
        "role=\"tooltip\"",
    ] {
        assert!(html.contains(attribute), "{attribute}: {html}");
    }
    for text in [
        "Select date range",
        "Approval needed",
        "Invalid range",
        "Confirmed dates",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
    assert!(!html.contains("Clear Locked"), "{html}");
}
