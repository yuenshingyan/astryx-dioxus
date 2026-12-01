use astryx_dioxus::{StreamingTextSpeed, UseStreamingTextOptions, use_streaming_text};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/use_streaming_text.rs"]
mod showcase;

use showcase::UseStreamingTextExamples;

#[test]
fn ssr_returns_the_full_target_for_instant_and_completed_streams() {
    fn app() -> Element {
        let options = Some(UseStreamingTextOptions {
            speed: StreamingTextSpeed::Instant,
        });
        let instant = use_streaming_text("Open **response", true, options);
        let complete = use_streaming_text("Complete response", false, None);
        let active = use_streaming_text("Not yet revealed", true, None);
        rsx! {
            p { "{instant}" }
            p { "{complete}" }
            p { "{active}" }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(
        render(&dom),
        "<p>Open **response</p><p>Complete response</p><p></p>"
    );
    assert_eq!(
        UseStreamingTextOptions::default().speed,
        StreamingTextSpeed::Natural
    );
}

#[test]
fn example_includes_the_pinned_streaming_response_and_story_names() {
    let mut dom = VirtualDom::new(UseStreamingTextExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for title in [
        "useStreamingText — Streaming Response",
        "Assistant response",
        "Regenerate",
        "Natural",
        "Fast",
        "Instant",
        "Bursty chunks (large backlog)",
        "Slow trickle",
        "Streaming Markdown",
    ] {
        assert!(html.contains(title), "missing {title}");
    }
}
