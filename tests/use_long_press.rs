use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{LongPressPoint, UseLongPressOptions};

#[path = "../examples/showcase/use_long_press.rs"]
mod showcase;

use showcase::UseLongPressExamples;

#[test]
fn options_default_to_an_enabled_500_ms_hold_with_ten_px_allowance() {
    fn app() -> Element {
        let report = use_callback(|_: LongPressPoint| ());
        let options = UseLongPressOptions::new(report);
        assert!(!options.disabled);
        assert_eq!(options.delay_ms, 500);
        assert_eq!(options.move_cancel_px, 10.0);
        rsx! { div {} }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
}

#[test]
fn example_has_a_visible_alternative_and_starts_with_details_closed() {
    let mut dom = VirtualDom::new(UseLongPressExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"long-press-note\""), "{html}");
    assert!(
        html.contains("<button type=\"button\">Show note details</button>"),
        "{html}"
    );
    assert!(html.contains("Disable touch and hold"), "{html}");
    assert!(
        html.contains("<output>Note details are closed</output>"),
        "{html}"
    );
    assert!(!html.contains("position:fixed"), "{html}");
}
