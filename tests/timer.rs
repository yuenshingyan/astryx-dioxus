use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{TextColor, TextSize, TextType, TextWeight, Timer, TimerFormat};

#[test]
fn native_time_owns_duration_and_receives_attributes() {
    let html = render_element(rsx! { Timer {
        id: "reading", "datetime": "caller-value", class: "custom", format: TimerFormat::Clock,
        start_time: 1_000.0,
    } });
    for expected in [
        "<span",
        "astryx-timer custom",
        "<time",
        "id=\"reading\"",
        "datetime=\"PT0S\"",
        "0:00",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert!(!html.contains("caller-value") && !html.contains("aria-live"));
    assert!(!html.contains(" role="), "{html}");

    let elapsed = render_element(rsx! { Timer {} });
    assert!(elapsed.contains("datetime=\"PT0S\""), "{elapsed}");
    assert!(elapsed.contains("0s</time>"), "{elapsed}");
    let wrapper = timer_wrapper(&elapsed);
    assert!(wrapper.contains("data-type=\"supporting\""), "{elapsed}");
    assert!(wrapper.contains("data-color=\"secondary\""), "{elapsed}");
    assert!(!wrapper.contains("data-size="), "{elapsed}");
    assert!(!wrapper.contains("astryx-text--weight-"), "{elapsed}");
}

fn timer_wrapper(html: &str) -> &str {
    html.split_once("<time").expect("native time element").0
}

#[test]
fn typography_options_are_forwarded_to_the_text_wrapper() {
    for text_type in [
        TextType::BODY,
        TextType::LARGE,
        TextType::LABEL,
        TextType::SUPPORTING,
        TextType::CODE,
        TextType::DISPLAY_1,
        TextType::DISPLAY_2,
        TextType::DISPLAY_3,
        TextType::INHERIT,
    ] {
        let name = text_type.as_str().to_owned();
        let html = render_element(rsx! { Timer { text_type } });
        assert!(
            timer_wrapper(&html).contains(&format!("data-type=\"{name}\"")),
            "{html}"
        );
        assert!(
            timer_wrapper(&html).contains("data-color=\"secondary\""),
            "{html}"
        );
    }
    for size in [
        TextSize::FourExtraSmall,
        TextSize::ThreeExtraSmall,
        TextSize::TwoExtraSmall,
        TextSize::ExtraSmall,
        TextSize::Small,
        TextSize::Base,
        TextSize::Large,
        TextSize::ExtraLarge,
        TextSize::TwoExtraLarge,
        TextSize::ThreeExtraLarge,
        TextSize::FourExtraLarge,
    ] {
        let html = render_element(rsx! { Timer { size } });
        let name = size.as_str();
        assert!(
            timer_wrapper(&html).contains(&format!("data-size=\"{name}\"")),
            "{html}"
        );
    }
    for color in [
        TextColor::PRIMARY,
        TextColor::SECONDARY,
        TextColor::DISABLED,
        TextColor::PLACEHOLDER,
        TextColor::ACCENT,
        TextColor::INHERIT,
    ] {
        let name = color.as_str().to_owned();
        let html = render_element(rsx! { Timer { color } });
        assert!(
            timer_wrapper(&html).contains(&format!("data-color=\"{name}\"")),
            "{html}"
        );
    }
    for weight in [
        TextWeight::Normal,
        TextWeight::Medium,
        TextWeight::Semibold,
        TextWeight::Bold,
    ] {
        let html = render_element(rsx! { Timer { weight } });
        let name = weight.as_str();
        assert!(
            timer_wrapper(&html).contains(&format!("astryx-text--weight-{name}")),
            "{html}"
        );
    }
}

#[test]
fn caller_can_opt_into_live_announcements_on_time_element() {
    let html = render_element(rsx! { Timer { "aria-live": "polite" } });
    let (wrapper, time) = html.split_once("<time").expect("native time element");
    assert!(!wrapper.contains("aria-live"), "{html}");
    assert!(time.contains("aria-live=\"polite\""), "{html}");
}
