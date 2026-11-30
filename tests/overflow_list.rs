use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{OverflowCollapseFrom, OverflowItem, OverflowList, SpacingStep};

fn visible_row(html: &str) -> &str {
    html.split_once("class=\"astryx-overflow-list__row\"")
        .expect("visible overflow row")
        .1
}

fn items(count: usize) -> Vec<Element> {
    (0..count)
        .map(|index| rsx! { span { key: "{index}", "Item {index}" } })
        .collect()
}

#[test]
fn default_gap_and_uncapped_items_with_no_visible_indicator() {
    // Construct the callback during the root render, when Dioxus has a runtime.
    let mut dom = VirtualDom::new(|| {
        rsx! {
            OverflowList {
                items: items(7),
                overflow_renderer: Callback::new(|_: Vec<OverflowItem>| rsx! { span { "Hidden items" } }),
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let row = visible_row(&html);
    assert!(html.contains("--_overflow-gap:var(--spacing-2)"), "{html}");
    assert!(html.contains("aria-hidden=\"true\"") && html.contains("inert"));
    for index in 0..7 {
        assert!(row.contains(&format!("Item {index}")), "{row}");
    }
    assert!(html.contains("Hidden items"), "missing sizing copy: {html}");
    assert!(!row.contains("Hidden items"), "{row}");
}

#[test]
fn each_gap_uses_its_shared_spacing_token() {
    for (gap, token) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0-5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1-5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        let html = render_element(rsx! { OverflowList { items: items(2), gap } });
        assert!(
            html.contains(&format!("--_overflow-gap:var(--spacing-{token})")),
            "{html}"
        );
    }
}

#[test]
fn contradictory_bounds_resolve_in_favor_of_the_floor() {
    let html = render_element(rsx! {
        OverflowList {
            items: items(9), min_visible_items: 6, max_visible_items: 4,
            collapse_from: OverflowCollapseFrom::Start,
        }
    });
    assert!(html.contains("data-min=\"6\"") && html.contains("data-max=\"6\""));
}
