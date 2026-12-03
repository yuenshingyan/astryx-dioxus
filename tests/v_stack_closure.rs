use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{SizeValue, SpacingStep, VStack};

fn assert_padding_edges(html: &str, tokens: [&str; 4]) {
    assert_eq!(html.matches("--_stack-padding-").count(), 4, "{html}");
    for (edge, token) in ["inline-start", "inline-end", "block-start", "block-end"]
        .into_iter()
        .zip(tokens)
    {
        assert!(
            html.contains(&format!("--_stack-padding-{edge}:var(--spacing-{token});")),
            "{edge}: {html}"
        );
        assert!(
            html.contains(&format!("astryx-stack--padding-{edge}")),
            "{edge}: {html}"
        );
    }
}

#[test]
fn assigned_padding_props_override_less_specific_values_at_every_spacing_step() {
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
        // Keep fallback values distinct from the tested value, including at zero.
        let (fallback, fallback_token) = if step == SpacingStep::Ten {
            (SpacingStep::Eight, "8")
        } else {
            (SpacingStep::Ten, "10")
        };
        assert_padding_edges(
            &render_element(rsx! {
                VStack {
                    padding: fallback, padding_inline: fallback,
                    padding_inline_start: step,
                }
            }),
            [token, fallback_token, fallback_token, fallback_token],
        );
        assert_padding_edges(
            &render_element(rsx! {
                VStack {
                    padding: fallback, padding_inline: fallback,
                    padding_inline_end: step,
                }
            }),
            [fallback_token, token, fallback_token, fallback_token],
        );
        assert_padding_edges(
            &render_element(rsx! {
                VStack { padding: fallback, padding_block: step }
            }),
            [fallback_token, fallback_token, token, token],
        );
        assert_padding_edges(
            &render_element(rsx! {
                VStack {
                    padding: fallback, padding_block: fallback,
                    padding_block_start: step,
                }
            }),
            [fallback_token, fallback_token, token, fallback_token],
        );
        for dir in ["ltr", "rtl"] {
            assert_padding_edges(
                &render_element(rsx! {
                    VStack {
                        dir,
                        padding: fallback, padding_block: fallback,
                        padding_block_end: step,
                    }
                }),
                [fallback_token, fallback_token, fallback_token, token],
            );
        }
        // A block-start edge must also win when the axis carries the tested value.
        assert_padding_edges(
            &render_element(rsx! {
                VStack {
                    padding: fallback, padding_block: step,
                    padding_block_start: fallback,
                }
            }),
            [fallback_token, fallback_token, fallback_token, token],
        );
    }
}

#[test]
fn every_dimension_accepts_open_numeric_and_css_values_after_caller_style() {
    for (value, expected) in [
        (SizeValue::from(0), "0px"),
        (SizeValue::from(137.25), "137.25px"),
        (SizeValue::from(12345), "12345px"),
        (SizeValue::from("37%"), "37%"),
        (SizeValue::from("calc(100% - 7px)"), "calc(100% - 7px)"),
        (SizeValue::from("var(--caller-size)"), "var(--caller-size)"),
        (SizeValue::from("inherit"), "inherit"),
    ] {
        let html = render_element(rsx! {
            VStack {
                style: "width:1px;height:2px;max-width:3px;min-height:4px;color:red",
                width: value.clone(), height: value.clone(),
                max_width: value.clone(), min_height: value,
            }
        });
        assert!(
            html.contains(&format!(
                "width:1px;height:2px;max-width:3px;min-height:4px;color:red;\
                 width:{expected};height:{expected};max-width:{expected};min-height:{expected};"
            )),
            "{html}"
        );
        for absent in ["inline-size:", "block-size:", "data-size="] {
            assert!(!html.contains(absent), "{html}");
        }
    }
}

#[test]
fn scrolling_is_opt_in_and_does_not_add_flex_resets_or_semantics() {
    let default = render_element(rsx! { VStack {} });
    let disabled = render_element(rsx! { VStack { is_scrollable: false } });
    let enabled = render_element(rsx! { VStack { is_scrollable: true } });
    assert_eq!(default, disabled);
    assert!(!default.contains("astryx-stack--scrollable"), "{default}");
    assert!(enabled.contains("astryx-stack--scrollable"), "{enabled}");
    for html in [&default, &enabled] {
        for absent in ["min-height:", "min-width:", "role=", "tabindex=", "aria-"] {
            assert!(!html.contains(absent), "{html}");
        }
    }
}
