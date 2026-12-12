use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Text, TextColor, TextSize, TextType, TextWeight, Timer, TimerFormat};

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
    for (size, name) in [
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
        let html = render_element(rsx! { Timer { size } });
        assert!(
            timer_wrapper(&html).contains(&format!("data-size=\"{name}\"")),
            "{html}"
        );
    }
    for (color, name) in [
        (TextColor::PRIMARY, "primary"),
        (TextColor::SECONDARY, "secondary"),
        (TextColor::DISABLED, "disabled"),
        (TextColor::PLACEHOLDER, "placeholder"),
        (TextColor::ACCENT, "accent"),
        (TextColor::INHERIT, "inherit"),
    ] {
        let html = render_element(rsx! { Timer { color } });
        assert!(
            timer_wrapper(&html).contains(&format!("data-color=\"{name}\"")),
            "{html}"
        );
    }
    for (weight, name) in [
        (TextWeight::Normal, "normal"),
        (TextWeight::Medium, "medium"),
        (TextWeight::Semibold, "semibold"),
        (TextWeight::Bold, "bold"),
    ] {
        let html = render_element(rsx! { Timer { weight } });
        assert!(
            timer_wrapper(&html).contains(&format!("astryx-text--weight-{name}")),
            "{html}"
        );
    }
}

#[test]
fn initial_duration_is_single_and_quiet_for_both_formats_and_explicit_origins() {
    for (format, label) in [(TimerFormat::Elapsed, "0s"), (TimerFormat::Clock, "0:00")] {
        for start_time in [None, Some(1_000.0)] {
            let html = render_element(rsx! { Timer { format, start_time } });
            assert_eq!(html.matches("<time ").count(), 1, "{html}");
            assert_eq!(html.matches("datetime=\"PT0S\"").count(), 1, "{html}");
            assert!(html.contains(&format!(">{label}</time>")), "{html}");
            assert!(!html.contains("aria-live"), "{html}");
            assert!(!html.contains(" role="), "{html}");
        }
    }
}

#[component]
fn MatchSurroundingTextFixture() -> Element {
    rsx! {
        Text {
            "Processing for "
            Timer { text_type: TextType::INHERIT, color: TextColor::INHERIT }
        }
    }
}

#[test]
fn match_surrounding_text_keeps_copy_and_timer_in_inline_text_wrappers() {
    // Build nested component children inside the SSR runtime, not before it starts.
    let html = render_element(rsx! { MatchSurroundingTextFixture {} });
    assert!(html.starts_with("<span"), "{html}");
    assert!(html.contains("Processing for <span"), "{html}");
    let timer = html
        .split_once("Processing for ")
        .expect("surrounding copy")
        .1;
    let wrapper = timer_wrapper(timer);
    assert!(wrapper.contains("data-type=\"inherit\""), "{html}");
    assert!(wrapper.contains("data-color=\"inherit\""), "{html}");
    assert!(!wrapper.contains("data-size="), "{html}");
    assert!(!wrapper.contains("astryx-text--weight-"), "{html}");
    assert!(timer.contains("0s</time></span></span>"), "{html}");
}

#[test]
fn prominent_elapsed_time_combines_body_large_primary_and_semibold() {
    let html = render_element(rsx! {
        Timer {
            text_type: TextType::BODY,
            size: TextSize::Large,
            color: TextColor::PRIMARY,
            weight: TextWeight::Semibold,
        }
    });
    let wrapper = timer_wrapper(&html);
    for expected in [
        "data-type=\"body\"",
        "data-size=\"lg\"",
        "data-color=\"primary\"",
        "astryx-text--weight-semibold",
    ] {
        assert!(wrapper.contains(expected), "{html}");
    }
    assert!(html.contains("datetime=\"PT0S\""), "{html}");
    assert!(html.contains("0s</time>"), "{html}");
}

#[test]
fn caller_can_opt_into_live_announcements_on_time_element() {
    let html = render_element(rsx! { Timer { "aria-live": "polite" } });
    let (wrapper, time) = html.split_once("<time").expect("native time element");
    assert!(!wrapper.contains("aria-live"), "{html}");
    assert!(time.contains("aria-live=\"polite\""), "{html}");
}
