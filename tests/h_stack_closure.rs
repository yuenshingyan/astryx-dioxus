use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{HStack, SpacingStep, StackCrossAlignment, StackMainAlignment, StackWrap};

#[test]
fn each_padding_edge_overrides_only_its_axis_and_preserves_other_edges() {
    for (step, token) in [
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
        for selected in 0..4 {
            let mut edges = [None; 4];
            edges[selected] = Some(step);
            let html = render_element(rsx! {
                HStack {
                    padding: SpacingStep::Ten,
                    padding_inline: SpacingStep::Half,
                    padding_block: SpacingStep::Three,
                    padding_inline_start: edges[0], padding_inline_end: edges[1],
                    padding_block_start: edges[2], padding_block_end: edges[3],
                }
            });
            for (index, edge) in ["inline-start", "inline-end", "block-start", "block-end"]
                .into_iter()
                .enumerate()
            {
                let expected = if index == selected {
                    token
                } else if index < 2 {
                    "0-5"
                } else {
                    "3"
                };
                assert!(
                    html.contains(&format!(
                        "--_stack-padding-{edge}:var(--spacing-{expected});"
                    )),
                    "step {step:?}, selected edge {selected}, checked edge {edge}: {html}"
                );
            }
        }
    }
}

#[test]
fn every_explicit_main_alignment_wins_every_alias() {
    let values = [
        StackMainAlignment::Start,
        StackMainAlignment::Center,
        StackMainAlignment::End,
        StackMainAlignment::Between,
        StackMainAlignment::Around,
        StackMainAlignment::Evenly,
    ];
    for explicit in values {
        let expected = render_element(rsx! { HStack { h_align: explicit } });
        for alias in values {
            let actual = render_element(rsx! {
                HStack { h_align: explicit, justify: alias }
            });
            assert_eq!(actual, expected, "explicit {explicit:?}, alias {alias:?}");
        }
    }
}

#[test]
fn every_explicit_cross_alignment_wins_every_alias() {
    let values = [
        StackCrossAlignment::Start,
        StackCrossAlignment::Center,
        StackCrossAlignment::End,
        StackCrossAlignment::Stretch,
    ];
    for explicit in values {
        let expected = render_element(rsx! { HStack { v_align: explicit } });
        for alias in values {
            let actual = render_element(rsx! {
                HStack { v_align: explicit, align: alias }
            });
            assert_eq!(actual, expected, "explicit {explicit:?}, alias {alias:?}");
        }
    }
}

#[test]
fn wrap_and_scroll_are_independent_and_direction_stays_horizontal() {
    for dir in ["ltr", "rtl"] {
        for (wrap, name) in [
            (None, None),
            (Some(StackWrap::Nowrap), Some("nowrap")),
            (Some(StackWrap::Wrap), Some("wrap")),
            (Some(StackWrap::WrapReverse), Some("wrap-reverse")),
        ] {
            for is_scrollable in [false, true] {
                let html = render_element(rsx! {
                    HStack { dir, wrap, is_scrollable, span { "A" } span { "B" } }
                });
                assert!(html.contains("data-direction=\"horizontal\""), "{html}");
                assert!(html.contains("astryx-stack--horizontal"), "{html}");
                assert!(!html.contains("astryx-stack--vertical"), "{html}");
                assert!(html.contains(&format!("dir=\"{dir}\"")), "{html}");
                assert_eq!(html.contains("astryx-stack--scrollable"), is_scrollable);
                if let Some(name) = name {
                    assert!(html.contains(&format!("data-wrap=\"{name}\"")), "{html}");
                    assert!(html.contains(&format!("astryx-stack--{name}")), "{html}");
                } else {
                    assert!(!html.contains("data-wrap="), "{html}");
                }
            }
        }
    }
    assert_eq!(
        render_element(rsx! { HStack {} }),
        render_element(rsx! { HStack { is_scrollable: false } }),
    );
}
