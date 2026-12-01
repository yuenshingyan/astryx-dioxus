use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TextColor, TextSize, TextType, TextWeight, Timestamp, TimestampFormat, TimestampTooltipEntry,
    TimestampTooltipFormat, TimestampWithOptions,
};

#[test]
fn absolute_timestamp_uses_supporting_secondary_text_around_the_native_time() {
    let render_timestamp = || {
        let mut dom = VirtualDom::new(|| {
            rsx! { Timestamp { value: 1_774_440_000, format: TimestampFormat::SystemDateTime } }
        });
        dom.rebuild_in_place();
        render(&dom)
    };
    let html = render_timestamp();
    let (wrapper, time) = html.split_once("<time ").expect("native time element");
    assert!(wrapper.starts_with("<span "), "{html}");
    for attribute in [r#"data-type="supporting""#, r#"data-color="secondary""#] {
        assert!(wrapper.contains(attribute), "{html}");
    }
    assert!(time.contains(r#"class="astryx-timestamp""#), "{html}");
    assert!(time.contains(r#"data-format="system_date_time""#), "{html}");
    assert!(
        time.ends_with(r#"datetime="2026-03-25T12:00:00Z">2026-03-25 12:00:00</time></span>"#),
        "{html}"
    );
    assert!(!html.contains("tabindex"), "{html}");
    assert!(!html.contains("aria-label"), "{html}");
    assert_eq!(html, render_timestamp());
}

#[test]
fn utc_timestamps_handle_pre_epoch_leap_days_and_year_bounds() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Timestamp { value: -1, format: TimestampFormat::UnixSeconds }
            Timestamp { value: 951_782_400, format: TimestampFormat::SystemDate }
            Timestamp { value: -62_135_596_800_i64, format: TimestampFormat::SystemTime }
            Timestamp { value: 253_402_300_799_i64, format: TimestampFormat::SystemDateTime }
            Timestamp { value: 253_402_300_800_i64, format: TimestampFormat::SystemDate }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (instant, text) in [
        ("1969-12-31T23:59:59Z", "-1"),
        ("2000-02-29T00:00:00Z", "2000-02-29"),
        ("0001-01-01T00:00:00Z", "00:00:00"),
        ("9999-12-31T23:59:59Z", "9999-12-31 23:59:59"),
    ] {
        assert!(
            html.contains(&format!("datetime=\"{instant}\">{text}</time>")),
            "{html}"
        );
    }
    assert_eq!(html.matches("<time ").count(), 4);
    assert!(!html.contains("tabindex"), "{html}");
}

#[test]
fn clock_dependent_formats_prerender_the_same_labeled_utc_date_and_time() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TimestampWithOptions { value: "2026-02-19T09:00:00-08:00", timezone_id: "Asia/Tokyo" }
            TimestampWithOptions { value: "2026-02-19T17:00:00Z", format: TimestampFormat::Relative }
            TimestampWithOptions { value: 1_771_520_400_i64, format: TimestampFormat::RelativeShort }
            TimestampWithOptions { value: "2026-02-30T17:00:00Z" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("<time ").count(), 3, "{html}");
    assert_eq!(
        html.matches(r#"data-format="date_time""#).count(),
        3,
        "{html}"
    );
    assert_eq!(
        html.matches(r#"datetime="2026-02-19T17:00:00Z">Feb 19, 2026, 5:00 PM UTC</time>"#)
            .count(),
        3,
        "{html}"
    );
    assert!(!html.contains("tabindex"), "{html}");
}

#[test]
fn configured_absolute_timestamp_is_focusable_unless_details_are_disabled() {
    let mut dom = VirtualDom::new(|| {
        let entries = vec![TimestampTooltipEntry {
            format: TimestampTooltipFormat::SystemDateTime,
            ..TimestampTooltipEntry::default()
        }];
        rsx! {
            TimestampWithOptions {
                value: "2026-02-19T17:00:00Z", format: TimestampFormat::Date,
                text_type: TextType::DISPLAY_3, color: TextColor::ACCENT,
                size: TextSize::ExtraSmall, weight: TextWeight::Semibold,
                tooltip_entries: entries.clone(),
            }
            TimestampWithOptions {
                value: "2026-02-19T17:00:00Z", format: TimestampFormat::Date,
                tooltip_entries: entries, has_tooltip: false,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for attribute in [
        r#"data-type="display-3""#,
        r#"data-color="accent""#,
        r#"data-size="xsm""#,
    ] {
        assert!(html.contains(attribute), "{html}");
    }
    assert!(html.contains("astryx-text--weight-semibold"), "{html}");
    assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
    assert_eq!(
        html.matches(r#"aria-label="Time details""#).count(),
        1,
        "{html}"
    );
    assert!(!html.contains("aria-controls"), "{html}");
}
