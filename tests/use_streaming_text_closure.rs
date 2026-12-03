use astryx_dioxus::{StreamingTextSpeed, UseStreamingTextOptions, use_streaming_text};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[test]
fn completed_targets_are_exact_for_every_speed_and_default() {
    fn app() -> Element {
        let target = "👩‍💻 cafe\u{301} **unfinished";
        let outputs = [
            None,
            Some(UseStreamingTextOptions {
                speed: StreamingTextSpeed::Natural,
            }),
            Some(UseStreamingTextOptions {
                speed: StreamingTextSpeed::Fast,
            }),
            Some(UseStreamingTextOptions {
                speed: StreamingTextSpeed::Instant,
            }),
        ]
        .map(|options| use_streaming_text(target, false, options));
        rsx! {
            for output in outputs {
                p { "{output}" }
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(render(&dom), "<p>👩‍💻 cafe\u{301} **unfinished</p>".repeat(4));
}

#[test]
fn active_ssr_streams_have_no_clock_but_instant_returns_accumulated_target() {
    fn app() -> Element {
        let target = "First chunk. Second chunk **unfinished";
        let natural = use_streaming_text(target, true, None);
        let fast = use_streaming_text(
            target,
            true,
            Some(UseStreamingTextOptions {
                speed: StreamingTextSpeed::Fast,
            }),
        );
        let instant = use_streaming_text(
            target,
            true,
            Some(UseStreamingTextOptions {
                speed: StreamingTextSpeed::Instant,
            }),
        );
        let empty = use_streaming_text("", false, None);
        rsx! {
            p { "{natural}" }
            p { "{fast}" }
            p { "{instant}" }
            p { "{empty}" }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(
        render(&dom),
        "<p></p><p></p><p>First chunk. Second chunk **unfinished</p><p></p>"
    );
}
