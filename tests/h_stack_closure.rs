use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{HStack, StackCrossAlignment, StackMainAlignment, StackWrap};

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
