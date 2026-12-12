use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CheckboxIndicatorState, CheckboxInput, IndicatorSize};

#[test]
fn controlled_values_and_sizes_preserve_default_flags() {
    for value in [
        CheckboxIndicatorState::Unchecked,
        CheckboxIndicatorState::Checked,
        CheckboxIndicatorState::Indeterminate,
    ] {
        for size in [IndicatorSize::Small, IndicatorSize::Medium] {
            let mut dom = VirtualDom::new_with_props(
                |(value, size)| rsx! { CheckboxInput { label: "Choice", value, size } },
                (value, size),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let input = html
                .split_once("<input ")
                .unwrap()
                .1
                .split('>')
                .next()
                .unwrap();
            assert!(input.contains("type=\"checkbox\""), "{html}");
            assert_eq!(
                input.contains("data-checked=\"true\""),
                value == CheckboxIndicatorState::Checked,
                "{html}"
            );
            assert_eq!(
                input.contains("data-mixed=\"true\""),
                value == CheckboxIndicatorState::Indeterminate,
                "{html}"
            );
            let size_name = if size == IndicatorSize::Small {
                "sm"
            } else {
                "md"
            };
            assert!(
                html.contains(&format!("data-size=\"{size_name}\"")),
                "{html}"
            );
            assert!(html.contains("data-hit-area=\"\""), "{html}");
            for absent in [
                "data-label-hidden",
                "aria-busy",
                "aria-disabled",
                "aria-readonly",
                "aria-required",
                " required",
                " readonly",
                " disabled",
                "Optional",
                "astryx-spinner",
            ] {
                assert!(!html.contains(absent), "unexpected {absent}: {html}");
            }
        }
    }
}

#[test]
fn required_wins_over_optional_in_every_flag_combination() {
    for (is_optional, is_required) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut dom = VirtualDom::new_with_props(
            |(is_optional, is_required)| {
                rsx! {
                    CheckboxInput { label: "Choice", value: CheckboxIndicatorState::Unchecked,
                        is_optional, is_required,
                    }
                }
            },
            (is_optional, is_required),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(
            html.contains("Optional"),
            is_optional && !is_required,
            "{html}"
        );
        assert_eq!(
            html.contains("aria-required=\"true\""),
            is_required,
            "{html}"
        );
        let input = html
            .split_once("<input ")
            .unwrap()
            .1
            .split('>')
            .next()
            .unwrap();
        assert_eq!(input.contains(" required"), is_required, "{html}");
    }
}
