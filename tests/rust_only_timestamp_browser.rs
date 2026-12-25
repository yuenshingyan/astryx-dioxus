use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TimestampFormat, TimestampTooltipEntry, TimestampTooltipFormat, TimestampWithOptions,
};

fn render_element(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(|element: Element| element, element);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn live_relative_timestamp_has_a_clock_free_hydration_placeholder() {
    let html = render_element(rsx! {
        TimestampWithOptions {
            value: "2026-02-20T00:15:00+05:45",
            format: TimestampFormat::RelativeShort,
            timezone_id: "Asia/Kathmandu",
            is_live: true,
        }
    });
    let time = html
        .split_once("<time ")
        .unwrap()
        .1
        .split_once("</time>")
        .unwrap()
        .0;
    assert!(time.contains("data-format=\"date_time\""), "{html}");
    assert!(
        time.contains("datetime=\"2026-02-19T18:30:00Z\">Feb 19, 2026, 6:30 PM UTC"),
        "{html}"
    );
    assert!(!time.contains("aria-label"), "{html}");
    assert!(!time.contains("tabindex"), "{html}");
}

#[test]
fn configured_details_keep_row_order_and_copy_the_formatted_value() {
    let html = render_element(rsx! {
        TimestampWithOptions {
            value: "1970-01-01T00:14:59.999+00:15",
            format: TimestampFormat::UnixSeconds,
            tooltip_entries: vec![
                TimestampTooltipEntry {
                    label: Some("Epoch".to_owned()),
                    format: TimestampTooltipFormat::UnixSeconds,
                    is_copyable: true,
                    ..TimestampTooltipEntry::default()
                },
                TimestampTooltipEntry {
                    label: Some("Wall time".to_owned()),
                    format: TimestampTooltipFormat::SystemDateTime,
                    ..TimestampTooltipEntry::default()
                },
            ],
        }
    });
    assert!(
        html.contains("datetime=\"1969-12-31T23:59:59.999Z\""),
        "{html}"
    );
    assert!(html.contains(">-1</time>"), "{html}");
    assert!(html.contains("tabindex=\"0\""), "{html}");
    assert!(
        html.find(">Epoch</dt>").unwrap() < html.find(">Wall time</dt>").unwrap(),
        "{html}"
    );
    assert!(html.contains("1969-12-31 23:59:59"), "{html}");
    assert!(html.contains("aria-label=\"Copy -1\""), "{html}");
    assert_eq!(html.matches("<button ").count(), 1, "{html}");
    assert!(html.contains("aria-live=\"polite\""), "{html}");
}

#[test]
fn opting_out_of_details_removes_the_copy_action_and_time_tab_stop() {
    let html = render_element(rsx! {
        TimestampWithOptions {
            value: 0,
            format: TimestampFormat::SystemTime,
            timezone_id: "UTC",
            has_tooltip: false,
            tooltip_entries: vec![TimestampTooltipEntry {
                label: Some("Hidden details".to_owned()),
                is_copyable: true,
                ..TimestampTooltipEntry::default()
            }],
        }
    });
    assert!(html.contains(">00:00:00</time>"), "{html}");
    assert!(!html.contains("tabindex"), "{html}");
    assert!(!html.contains("Hidden details"), "{html}");
    assert!(!html.contains("<button"), "{html}");
}
