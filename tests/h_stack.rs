use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    HStack, SizeValue, SpacingStep, Stack, StackCrossAlignment, StackDirection, StackMainAlignment,
    StackRenderProps, StackWrap,
};

#[test]
fn matches_stack_with_explicit_axis_and_precedence() {
    let actual = render_element(rsx! {
        HStack {
            h_align: StackMainAlignment::Between, justify: StackMainAlignment::End,
            v_align: StackCrossAlignment::Center, align: StackCrossAlignment::Stretch,
            gap: SpacingStep::Two, padding: SpacingStep::Four, padding_inline_start: SpacingStep::Zero,
            width: SizeValue::from(240), height: SizeValue::from("3rem"), wrap: StackWrap::Wrap,
            is_scrollable: true, class: "custom", style: "color:inherit", id: "row",
            button { "First" } a { href: "#row", "Second" }
        }
    });
    let expected = render_element(rsx! {
        Stack {
            direction: StackDirection::Horizontal,
            justify: StackMainAlignment::Between, align: StackCrossAlignment::Center,
            gap: SpacingStep::Two, padding: SpacingStep::Four, padding_inline_start: SpacingStep::Zero,
            width: SizeValue::from(240), height: SizeValue::from("3rem"), wrap: StackWrap::Wrap,
            is_scrollable: true, class: "custom", style: "color:inherit", id: "row",
            button { "First" } a { href: "#row", "Second" }
        }
    });
    assert_eq!(actual, expected);
}

#[test]
fn aliases_and_native_root_pass_through_without_extra_semantics() {
    fn app() -> Element {
        rsx! {
            HStack {
                justify: StackMainAlignment::End, align: StackCrossAlignment::Start,
                as_element: |props: StackRenderProps| rsx! { nav { ..props.attributes, {props.children} } },
                "aria-label": "Example pages", "data-test": "caller",
                a { href: "#overview", "Overview" }
                a { href: "#patterns", "Patterns" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.starts_with("<nav ") && html.ends_with("</nav>"),
        "{html}"
    );
    for expected in [
        "astryx-stack--horizontal",
        "astryx-stack--justify-end",
        "astryx-stack--align-start",
        "data-test=\"caller\"",
        "aria-label=\"Example pages\"",
        "><a href=\"#overview\">Overview</a><a href=\"#patterns\">Patterns</a></nav>",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    for absent in ["<div", "role=", "tabindex="] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn default_root_is_a_plain_div_with_no_implicit_gap_or_wrap() {
    let html = render_element(rsx! { HStack { span { "First" } span { "Second" } } });
    assert!(
        html.starts_with("<div ") && html.ends_with("</div>"),
        "{html}"
    );
    assert!(html.contains("data-direction=\"horizontal\""), "{html}");
    assert!(
        html.contains("><span>First</span><span>Second</span></div>"),
        "{html}"
    );
    for absent in [
        "role=",
        "tabindex=",
        "aria-",
        "data-gap=",
        "data-wrap=",
        "--_stack-gap:",
        "astryx-stack--scrollable",
    ] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn source_example_gap_two_is_explicit_not_a_universal_default() {
    let example = render_element(rsx! {
        HStack { gap: SpacingStep::Two,
            span { "Item 1" }
            span { "Item 2" }
        }
    });
    let omitted = render_element(rsx! {
        HStack {
            span { "Item 1" }
            span { "Item 2" }
        }
    });
    for html in [&example, &omitted] {
        assert!(html.contains("data-direction=\"horizontal\""), "{html}");
        assert!(
            html.contains("><span>Item 1</span><span>Item 2</span></div>"),
            "{html}"
        );
    }
    assert!(example.contains("data-gap=\"2\""), "{example}");
    assert!(
        example.contains("--_stack-gap:var(--spacing-2);"),
        "{example}"
    );
    assert!(!omitted.contains("data-gap="), "{omitted}");
    assert!(!omitted.contains("--_stack-gap:"), "{omitted}");
    assert_ne!(example, omitted);
}

#[test]
fn both_spellings_accept_every_axis_value() {
    for (value, name) in [
        (StackMainAlignment::Start, "start"),
        (StackMainAlignment::Center, "center"),
        (StackMainAlignment::End, "end"),
        (StackMainAlignment::Between, "between"),
        (StackMainAlignment::Around, "around"),
        (StackMainAlignment::Evenly, "evenly"),
    ] {
        let explicit = render_element(rsx! { HStack { h_align: value } });
        let alias = render_element(rsx! { HStack { justify: value } });
        assert!(
            explicit.contains(&format!("astryx-stack--justify-{name}")),
            "{explicit}"
        );
        assert_eq!(explicit, alias);
    }
    for (value, name) in [
        (StackCrossAlignment::Start, "start"),
        (StackCrossAlignment::Center, "center"),
        (StackCrossAlignment::End, "end"),
        (StackCrossAlignment::Stretch, "stretch"),
    ] {
        let explicit = render_element(rsx! { HStack { v_align: value } });
        let alias = render_element(rsx! { HStack { align: value } });
        assert!(
            explicit.contains(&format!("astryx-stack--align-{name}")),
            "{explicit}"
        );
        assert_eq!(explicit, alias);
    }
}

#[test]
fn all_spacing_steps_reach_gap_and_each_padding_tier() {
    for (step, numeric, token) in [
        (SpacingStep::Zero, "0", "0"),
        (SpacingStep::Half, "0.5", "0-5"),
        (SpacingStep::One, "1", "1"),
        (SpacingStep::OneAndHalf, "1.5", "1-5"),
        (SpacingStep::Two, "2", "2"),
        (SpacingStep::Three, "3", "3"),
        (SpacingStep::Four, "4", "4"),
        (SpacingStep::Five, "5", "5"),
        (SpacingStep::Six, "6", "6"),
        (SpacingStep::Eight, "8", "8"),
        (SpacingStep::Ten, "10", "10"),
    ] {
        let fallback = if step == SpacingStep::Ten {
            SpacingStep::Two
        } else {
            SpacingStep::Ten
        };
        let broad = render_element(rsx! { HStack { gap: step, padding: step } });
        let axes = render_element(rsx! {
            HStack { padding: fallback, padding_inline: step, padding_block: step }
        });
        let edges = render_element(rsx! {
            HStack { padding: fallback, padding_inline: fallback, padding_block: fallback,
                padding_inline_start: step, padding_inline_end: step,
                padding_block_start: step, padding_block_end: step,
            }
        });
        assert!(
            broad.contains(&format!("data-gap=\"{numeric}\"")),
            "{broad}"
        );
        assert!(
            broad.contains(&format!("--_stack-gap:var(--spacing-{token});")),
            "{broad}"
        );
        for html in [broad, axes, edges] {
            for edge in ["inline-start", "inline-end", "block-start", "block-end"] {
                assert!(
                    html.contains(&format!("--_stack-padding-{edge}:var(--spacing-{token});")),
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn explicit_dimensions_follow_conflicting_caller_styles() {
    let html = render_element(rsx! {
        HStack {
            class: "caller-row",
            style: "color:red;width:10px;height:20px;max-width:30px;min-height:5px",
            width: SizeValue::from(300), height: SizeValue::from("3rem"),
            max_width: SizeValue::from("100%"), min_height: SizeValue::from(0),
            "Content"
        }
    });
    assert!(
        html.contains("astryx-stack astryx-stack--horizontal caller-row"),
        "{html}"
    );
    assert!(
        html.contains(concat!(
            "color:red;width:10px;height:20px;max-width:30px;min-height:5px;",
            "width:300px;height:3rem;max-width:100%;min-height:0px;"
        )),
        "{html}"
    );
}
