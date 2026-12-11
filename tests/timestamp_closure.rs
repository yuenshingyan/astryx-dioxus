use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TextColor, TextSize, TextType, TextWeight, Timestamp, TimestampFormat, TimestampWithOptions,
    TimestampWithOptionsProps,
};

fn render_element(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(|element: Element| element, element);
    dom.rebuild_in_place();
    render(&dom)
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
