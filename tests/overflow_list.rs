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
        .map(|index| rsx! { span { key: "{index}", "data-test-index": "{index}", "Item {index}" } })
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
fn default_bounds_and_collapse_edge_keep_every_item_in_order() {
    let html = render_element(rsx! { OverflowList { items: items(17) } });
    assert!(html.contains("data-min=\"0\""), "{html}");
    assert!(html.contains("data-max=\"17\""), "{html}");
    assert!(html.contains("data-collapse=\"end\""), "{html}");
    assert_visible_indices(&html, &(0..17).collect::<Vec<_>>());
}

fn assert_visible_indices(html: &str, expected: &[usize]) {
    let row = visible_row(html);
    let actual = row
        .split("data-test-index=\"")
        .skip(1)
        .map(|part| {
            part.split_once('"')
                .expect("closing attribute quote")
                .0
                .parse::<usize>()
                .expect("numeric item index")
        })
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "{html}");
}

#[test]
fn arbitrary_bounds_select_exact_prefix_or_suffix_and_clamp_to_item_count() {
    for (minimum, maximum, expected_count) in [
        (0, Some(0), 0),
        (0, Some(11), 11),
        (13, Some(11), 13),
        (11, Some(13), 13),
        (0, Some(usize::MAX), 17),
        (usize::MAX, Some(0), 17),
        (usize::MAX, None, 17),
        (0, None, 17),
    ] {
        for collapse_from in [OverflowCollapseFrom::End, OverflowCollapseFrom::Start] {
            let html = render_element(rsx! {
                OverflowList {
                    items: items(17), min_visible_items: minimum,
                    max_visible_items: maximum, collapse_from,
                }
            });
            let floor = minimum.min(17);
            assert!(html.contains(&format!("data-min=\"{floor}\"")), "{html}");
            assert!(
                html.contains(&format!("data-max=\"{expected_count}\"")),
                "{html}"
            );
            let expected = match collapse_from {
                OverflowCollapseFrom::End => (0..expected_count).collect::<Vec<_>>(),
                OverflowCollapseFrom::Start => (17 - expected_count..17).collect::<Vec<_>>(),
            };
            assert_visible_indices(&html, &expected);
        }
    }
}

#[test]
fn empty_list_clamps_nonzero_bounds_without_rendering_items() {
    let html = render_element(rsx! {
        OverflowList {
            items: items(0), min_visible_items: usize::MAX,
            max_visible_items: usize::MAX,
            collapse_from: OverflowCollapseFrom::Start,
        }
    });
    assert!(html.contains("data-min=\"0\""), "{html}");
    assert!(html.contains("data-max=\"0\""), "{html}");
    assert_visible_indices(&html, &[]);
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
