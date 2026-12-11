use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CalendarSystem, InternationalizationProvider, TextColor, TextSize, TextType, TextWeight,
    Timestamp, TimestampFormat, TimestampTooltipEntry, TimestampTooltipFormat,
    TimestampWithOptions, TimestampWithOptionsProps,
};

fn render_element(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(|element: Element| element, element);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn tooltip_entries_default_to_full_inherited_read_only_and_share_the_action_column() {
    let defaults = TimestampTooltipEntry::default();
    assert_eq!(defaults.label, None);
    assert_eq!(defaults.timezone_id, None);
    assert_eq!(defaults.format, TimestampTooltipFormat::Full);
    assert!(!defaults.is_copyable);

    for has_copy in [false, true] {
        let html = render_element(rsx! {
            TimestampWithOptions {
                value: "2026-02-19T17:00:00Z", format: TimestampFormat::Date,
                tooltip_entries: vec![
                    TimestampTooltipEntry { label: Some("Friendly".to_owned()), ..defaults.clone() },
                    TimestampTooltipEntry {
                        label: Some("Epoch".to_owned()), format: TimestampTooltipFormat::UnixSeconds,
                        is_copyable: has_copy, ..defaults.clone()
                    },
                    TimestampTooltipEntry {
                        format: TimestampTooltipFormat::SystemTime,
                        is_copyable: has_copy, ..defaults.clone()
                    },
                ],
            }
        });
        assert!(html.contains("tabindex=\"0\""), "{html}");
        assert!(html.contains("data-labels=\"true\""), "{html}");
        for text in [
            "Friendly",
            "Epoch",
            "February 19, 2026 at 5:00:00 PM UTC",
            "1771520400",
            "17:00:00",
        ] {
            assert!(html.contains(text), "{html}");
        }
        assert_eq!(html.contains("data-actions=\"true\""), has_copy, "{html}");
        assert_eq!(
            html.matches("astryx-timestamp-details__action").count(),
            if has_copy { 3 } else { 0 },
            "{html}"
        );
        assert_eq!(
            html.matches("<button ").count(),
            if has_copy { 2 } else { 0 },
            "{html}"
        );
        if has_copy {
            assert!(html.contains("aria-label=\"Copy 1771520400\""), "{html}");
            assert!(html.contains("aria-label=\"Copy 17:00:00\""), "{html}");
        }
        assert!(!html.contains("Copy February"), "read-only row: {html}");
    }
}

#[test]
fn all_timestamp_formats_render_the_expected_text_and_effective_format() {
    for (format, effective, text) in [
        (
            TimestampFormat::Relative,
            "date_time",
            "Feb 19, 2026, 5:00 PM UTC",
        ),
        (
            TimestampFormat::RelativeShort,
            "date_time",
            "Feb 19, 2026, 5:00 PM UTC",
        ),
        (
            TimestampFormat::Auto,
            "date_time",
            "Feb 19, 2026, 5:00 PM UTC",
        ),
        (TimestampFormat::Date, "date", "Feb 19, 2026"),
        (TimestampFormat::DateLong, "date_long", "February 19, 2026"),
        (
            TimestampFormat::DateWeekday,
            "date_weekday",
            "Thu, Feb 19, 2026",
        ),
        (
            TimestampFormat::DateTime,
            "date_time",
            "Feb 19, 2026, 5:00 PM",
        ),
        (TimestampFormat::Time, "time", "5:00 PM"),
        (TimestampFormat::SystemDate, "system_date", "2026-02-19"),
        (
            TimestampFormat::SystemDateTime,
            "system_date_time",
            "2026-02-19 17:00:00",
        ),
        (TimestampFormat::SystemTime, "system_time", "17:00:00"),
        (TimestampFormat::UnixSeconds, "unix_seconds", "1771520400"),
    ] {
        let html = render_element(rsx! { Timestamp { value: 1_771_520_400_i64, format } });
        assert!(
            html.contains(&format!("data-format=\"{effective}\"")),
            "{html}"
        );
        assert!(
            html.contains(&format!("datetime=\"2026-02-19T17:00:00Z\">{text}</time>")),
            "{format:?}: {html}"
        );
    }
    let default_html = render_element(rsx! { Timestamp { value: 1_771_520_400_i64 } });
    let auto_html = render_element(rsx! {
        Timestamp { value: 1_771_520_400_i64, format: TimestampFormat::Auto }
    });
    assert_eq!(default_html, auto_html);
}

#[test]
fn timestamp_forwards_every_text_type_and_defaults_to_supporting_secondary() {
    for (text_type, name) in [
        (TextType::BODY, "body"),
        (TextType::LARGE, "large"),
        (TextType::LABEL, "label"),
        (TextType::SUPPORTING, "supporting"),
        (TextType::CODE, "code"),
        (TextType::DISPLAY_1, "display-1"),
        (TextType::DISPLAY_2, "display-2"),
        (TextType::DISPLAY_3, "display-3"),
        (TextType::INHERIT, "inherit"),
    ] {
        let html = render_element(rsx! {
            TimestampWithOptions { value: 0, format: TimestampFormat::UnixSeconds, text_type }
        });
        let (wrapper, _) = html.split_once("<time ").expect("semantic time child");
        assert!(wrapper.contains(&format!("data-type=\"{name}\"")), "{html}");
        assert!(wrapper.contains("data-color=\"secondary\""), "{html}");
    }
    let html = render_element(rsx! { TimestampWithOptions { value: 0 } });
    assert!(html.contains("data-type=\"supporting\""), "{html}");
    assert!(html.contains("data-color=\"secondary\""), "{html}");
}

#[test]
fn timestamp_forwards_every_size_color_and_weight_override() {
    for (size, size_name) in [
        (TextSize::FourExtraSmall, "4xs"),
        (TextSize::ThreeExtraSmall, "3xs"),
        (TextSize::TwoExtraSmall, "2xs"),
        (TextSize::ExtraSmall, "xsm"),
        (TextSize::Small, "sm"),
        (TextSize::Base, "base"),
        (TextSize::Large, "lg"),
        (TextSize::ExtraLarge, "xl"),
        (TextSize::TwoExtraLarge, "2xl"),
        (TextSize::ThreeExtraLarge, "3xl"),
        (TextSize::FourExtraLarge, "4xl"),
    ] {
        for (color, color_name) in [
            (TextColor::PRIMARY, "primary"),
            (TextColor::SECONDARY, "secondary"),
            (TextColor::DISABLED, "disabled"),
            (TextColor::PLACEHOLDER, "placeholder"),
            (TextColor::ACCENT, "accent"),
            (TextColor::INHERIT, "inherit"),
        ] {
            for (weight, weight_name) in [
                (TextWeight::Normal, "normal"),
                (TextWeight::Medium, "medium"),
                (TextWeight::Semibold, "semibold"),
                (TextWeight::Bold, "bold"),
            ] {
                let html = render_element(rsx! {
                    TimestampWithOptions {
                        value: 0, format: TimestampFormat::UnixSeconds,
                        size, color: color.clone(), weight,
                    }
                });
                let (wrapper, _) = html.split_once("<time ").expect("semantic time child");
                for attribute in [
                    format!("data-size=\"{size_name}\""),
                    format!("data-color=\"{color_name}\""),
                    format!("astryx-text--weight-{weight_name}"),
                ] {
                    assert!(wrapper.contains(&attribute), "{html}");
                }
                assert!(html.contains(">0</time>"), "{html}");
            }
        }
    }
}

#[test]
fn auto_threshold_defaults_to_seven_days_and_accepts_an_override() {
    let defaults = TimestampWithOptionsProps::builder().value(0).build();
    assert_eq!(defaults.format, TimestampFormat::Auto);
    assert_eq!(defaults.auto_threshold, 604_800);
    let custom = TimestampWithOptionsProps::builder()
        .value(0)
        .auto_threshold(3600)
        .build();
    assert_eq!(custom.auto_threshold, 3600);
}

#[test]
fn timestamp_tooltip_zone_and_live_defaults_and_overrides() {
    let defaults = TimestampWithOptionsProps::builder().value(0).build();
    assert!(defaults.has_tooltip);
    assert!(!defaults.is_timezone_shown);
    assert!(!defaults.is_live);
    assert_eq!(defaults.timezone_id, None);
    let custom = TimestampWithOptionsProps::builder()
        .value(0)
        .has_tooltip(false)
        .is_timezone_shown(true)
        .is_live(true)
        .build();
    assert!(!custom.has_tooltip);
    assert!(custom.is_timezone_shown);
    assert!(custom.is_live);
}

#[test]
fn prerender_clock_formats_ignore_zone_and_live_flags_until_client_effect() {
    for format in [
        TimestampFormat::Relative,
        TimestampFormat::RelativeShort,
        TimestampFormat::Auto,
    ] {
        let baseline = render_element(rsx! {
            TimestampWithOptions { value: 1_771_520_400_i64, format }
        });
        for timezone_id in [
            None,
            Some("local"),
            Some("Asia/Tokyo"),
            Some("America/New_York"),
        ] {
            for is_live in [false, true] {
                for is_timezone_shown in [false, true] {
                    let html = render_element(rsx! {
                        TimestampWithOptions {
                            value: 1_771_520_400_i64, format,
                            timezone_id: timezone_id.map(str::to_owned),
                            is_live, is_timezone_shown,
                        }
                    });
                    assert_eq!(html, baseline, "{format:?}, {timezone_id:?}");
                    assert!(html.contains("data-format=\"date_time\""), "{html}");
                    assert!(
                        html.contains(
                            "datetime=\"2026-02-19T17:00:00Z\">Feb 19, 2026, 5:00 PM UTC</time>"
                        ),
                        "{html}"
                    );
                    assert!(!html.contains("tabindex"), "{html}");
                    assert!(!html.contains("aria-label"), "{html}");
                }
            }
        }
    }
}

#[test]
fn zone_suffix_only_changes_localized_time_and_date_time_in_utc_ssr() {
    for (format, text) in [
        (TimestampFormat::Date, "Feb 19, 2026"),
        (TimestampFormat::DateLong, "February 19, 2026"),
        (TimestampFormat::DateWeekday, "Thu, Feb 19, 2026"),
        (TimestampFormat::DateTime, "Feb 19, 2026, 5:00 PM"),
        (TimestampFormat::Time, "5:00 PM"),
        (TimestampFormat::SystemDate, "2026-02-19"),
        (TimestampFormat::SystemDateTime, "2026-02-19 17:00:00"),
        (TimestampFormat::SystemTime, "17:00:00"),
        (TimestampFormat::UnixSeconds, "1771520400"),
    ] {
        for is_timezone_shown in [false, true] {
            let html = render_element(rsx! {
                TimestampWithOptions {
                    value: 1_771_520_400_i64, format, timezone_id: "UTC", is_timezone_shown,
                }
            });
            let suffix = if is_timezone_shown
                && matches!(format, TimestampFormat::DateTime | TimestampFormat::Time)
            {
                " UTC"
            } else {
                ""
            };
            assert!(html.contains(&format!(">{text}{suffix}</time>")), "{html}");
        }
    }
}

#[test]
fn provider_calendars_leave_calendar_neutral_ssr_formats_and_placeholders_unchanged() {
    fn time_markup(html: &str) -> &str {
        let start = html.find("<time ").expect("semantic time element");
        let end = html[start..]
            .find("</time>")
            .expect("closed semantic time element")
            + start
            + "</time>".len();
        &html[start..end]
    }

    for format in [
        TimestampFormat::Time,
        TimestampFormat::SystemDate,
        TimestampFormat::SystemDateTime,
        TimestampFormat::SystemTime,
        TimestampFormat::UnixSeconds,
        TimestampFormat::Relative,
        TimestampFormat::RelativeShort,
        TimestampFormat::Auto,
    ] {
        let baseline = render_element(rsx! {
            TimestampWithOptions { value: 1_771_520_400_i64, format, timezone_id: "UTC" }
        });
        for calendar in [
            CalendarSystem("buddhist"),
            CalendarSystem("roc"),
            CalendarSystem("japanese"),
        ] {
            let html = render_element(rsx! {
                InternationalizationProvider { locale: "en-US", calendar,
                    TimestampWithOptions { value: 1_771_520_400_i64, format, timezone_id: "UTC" }
                }
            });
            // Text's generated truncation ID can differ across provider scopes.
            // Compare the complete time element: attributes and visible content.
            assert_eq!(
                time_markup(&html),
                time_markup(&baseline),
                "{format:?}, {calendar:?}"
            );
        }
    }
}

#[test]
fn unix_seconds_ssr_is_independent_of_named_viewer_or_unknown_zone() {
    let baseline = render_element(rsx! {
        TimestampWithOptions { value: -1, format: TimestampFormat::UnixSeconds }
    });
    for timezone_id in ["UTC", "Asia/Kathmandu", "local", "Timestamp/Unknown"] {
        let html = render_element(rsx! {
            TimestampWithOptions { value: -1, format: TimestampFormat::UnixSeconds, timezone_id }
        });
        assert_eq!(html, baseline, "{timezone_id}");
        assert!(html.contains("datetime=\"1969-12-31T23:59:59Z\">-1</time>"));
    }
}

#[test]
fn unix_seconds_and_offset_iso_inputs_name_the_same_instant() {
    let unix = render_element(rsx! {
        TimestampWithOptions { value: 1_771_520_400_i64, format: TimestampFormat::SystemDateTime }
    });
    for value in [
        "2026-02-19T17:00:00Z",
        "2026-02-19T09:00:00-08:00",
        "2026-02-19T22:45:00+05:45",
    ] {
        let iso = render_element(rsx! {
            TimestampWithOptions { value, format: TimestampFormat::SystemDateTime }
        });
        assert_eq!(iso, unix, "{value}");
    }
    for value in ["not-a-date", "2026-02-30T17:00:00Z", "2026-02-19T25:00:00Z"] {
        let html = render_element(rsx! { TimestampWithOptions { value } });
        assert!(!html.contains("<time"), "{html}");
    }
}
