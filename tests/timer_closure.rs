use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Text, TextColor, TextSize, TextType, TextWeight, Timer};

#[component]
fn InlineStatusFixture() -> Element {
    rsx! {
        Text { text_type: TextType::BODY, color: TextColor::PRIMARY,
            "Processing for "
            Timer { text_type: TextType::INHERIT, color: TextColor::INHERIT }
        }
    }
}

#[test]
fn inline_status_copy_inherits_body_primary_without_overrides() {
    let html = render_element(rsx! { InlineStatusFixture {} });
    let (copy, timer) = html.split_once("Processing for ").expect("status copy");
    assert!(copy.starts_with("<span"), "{html}");
    assert!(copy.contains("data-type=\"body\""), "{html}");
    assert!(copy.contains("data-color=\"primary\""), "{html}");
    let (wrapper, time) = timer.split_once("<time").expect("native duration");
    assert!(wrapper.starts_with("<span"), "{html}");
    assert!(wrapper.contains("data-type=\"inherit\""), "{html}");
    assert!(wrapper.contains("data-color=\"inherit\""), "{html}");
    assert!(!wrapper.contains("data-size="), "{html}");
    assert!(!wrapper.contains("astryx-text--weight-"), "{html}");
    assert!(time.contains("datetime=\"PT0S\""), "{html}");
    assert!(time.contains(">0s</time></span></span>"), "{html}");
}

#[test]
fn typography_default_and_emphasis_keep_the_same_initial_duration() {
    let default = render_element(rsx! { Timer { start_time: 1_000.0 } });
    let emphasized = render_element(rsx! {
        Timer {
            start_time: 1_000.0,
            text_type: TextType::BODY,
            size: TextSize::ExtraLarge,
            color: TextColor::PRIMARY,
            weight: TextWeight::Semibold,
        }
    });
    let default_wrapper = default.split_once("<time").expect("default time").0;
    assert!(
        default_wrapper.contains("data-type=\"supporting\""),
        "{default}"
    );
    assert!(
        default_wrapper.contains("data-color=\"secondary\""),
        "{default}"
    );
    assert!(!default_wrapper.contains("data-size="), "{default}");
    assert!(
        !default_wrapper.contains("astryx-text--weight-"),
        "{default}"
    );
    let emphasized_wrapper = emphasized.split_once("<time").expect("emphasized time").0;
    for expected in [
        "data-type=\"body\"",
        "data-color=\"primary\"",
        "data-size=\"xl\"",
        "astryx-text--weight-semibold",
    ] {
        assert!(emphasized_wrapper.contains(expected), "{emphasized}");
    }
    for html in [&default, &emphasized] {
        assert_eq!(html.matches("<time ").count(), 1, "{html}");
        assert!(html.contains("datetime=\"PT0S\""), "{html}");
        assert!(html.contains(">0s</time>"), "{html}");
    }
}
