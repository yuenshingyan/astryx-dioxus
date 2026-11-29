use astryx_dioxus::{DateRange, DateRangeInput};
use dioxus::prelude::*;

#[test]
fn span_limits_do_not_mark_committed_ranges_invalid() {
    fn reject_change(_: Option<DateRange>) {
        panic!("render must not change the committed range");
    }

    let mut dom = VirtualDom::new(|| {
        rsx! {
            DateRangeInput {
                label: "Short committed range",
                value: DateRange { start: "2026-04-10".into(), end: "2026-04-11".into() },
                min_range_span: 3,
                on_change: reject_change,
            }
            DateRangeInput {
                label: "Long committed range",
                value: DateRange { start: "2026-05-10".into(), end: "2026-05-18".into() },
                max_range_span: 7,
                on_change: reject_change,
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(!html.contains("<input "), "{html}");
    for range in ["2026-04-10 – 2026-04-11", "2026-05-10 – 2026-05-18"] {
        assert!(html.contains(range), "{html}");
    }
    assert_eq!(
        html.matches("aria-haspopup=\"dialog\"").count(),
        2,
        "{html}"
    );
    assert!(!html.contains("aria-invalid"), "{html}");
    assert!(!html.contains("Choose a range within"), "{html}");
}
