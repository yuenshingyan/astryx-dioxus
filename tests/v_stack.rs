use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    SizeValue, SpacingStep, Stack, StackCrossAlignment, StackDirection, StackMainAlignment,
    StackRenderProps, StackWrap, VStack,
};

use self::showcase::VStackExamples;

#[path = "../examples/showcase/v_stack.rs"]
mod showcase;

#[test]
fn matches_stack_with_explicit_axis_and_precedence() {
    let actual = render_element(rsx! {
        VStack {
            v_align: StackMainAlignment::Between, justify: StackMainAlignment::End,
            h_align: StackCrossAlignment::Center, align: StackCrossAlignment::Stretch,
            gap: SpacingStep::Two, padding: SpacingStep::Four, padding_inline_start: SpacingStep::Zero,
            width: SizeValue::from(240), height: SizeValue::from("3rem"), wrap: StackWrap::Wrap,
            is_scrollable: true, class: "custom", style: "color:inherit", id: "row",
            button { "First" } a { href: "#row", "Second" }
        }
    });
    let expected = render_element(rsx! {
        Stack {
            direction: StackDirection::Vertical,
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
fn caller_customization_preserves_family_theme_reflections_for_every_wrap() {
    for (wrap, name) in [
        (StackWrap::Nowrap, "nowrap"),
        (StackWrap::Wrap, "wrap"),
        (StackWrap::WrapReverse, "wrap-reverse"),
    ] {
        let html = render_element(rsx! {
            VStack {
                class: "caller-layout caller-spacing", style: "row-gap:13px;align-items:center",
                gap: SpacingStep::Two, wrap,
                span { "First" } span { "Second" }
            }
        });
        for expected in [
            "astryx-stack ",
            "caller-layout caller-spacing",
            "row-gap:13px;align-items:center",
            "data-direction=\"vertical\"",
            "data-gap=\"2\"",
            &format!("data-wrap=\"{name}\""),
        ] {
            assert!(html.contains(expected), "{html}");
        }
        for absent in ["data-color=", "data-elevation=", "data-type="] {
            assert!(!html.contains(absent), "{html}");
        }
    }
}

#[test]
fn named_templates_keep_source_content_and_gap_composition() {
    let html = render_element(rsx! { VStackExamples {} });
    let basic = html.split_once("id=\"v-stack-basic\"").unwrap().1;
    let basic = basic.split("<h3>").next().unwrap();
    assert!(html.contains("<h3>VStack — Basic</h3>"), "{html}");
    assert!(html.contains("<h3>V Stack</h3>"), "{html}");
    let heading = basic.find("Weekly Report").unwrap();
    let first = basic
        .find("VStack arranges its children in a vertical column.")
        .unwrap();
    let second = basic
        .find("The gap prop controls the spacing between each item.")
        .unwrap();
    assert!(heading < first && first < second, "{basic}");
    assert_eq!(basic.matches("<h5").count(), 1, "{basic}");
    assert_eq!(basic.matches("<p ").count(), 2, "{basic}");
    assert_eq!(basic.matches("margin:0").count(), 2, "{basic}");
    for step in [2, 4, 6] {
        let marker = format!("id=\"v-stack-gap-{step}\"");
        let (before, after) = html.split_once(&marker).unwrap();
        let opening = format!(
            "{}{}",
            before.rsplit_once('<').unwrap().1,
            after.split_once('>').unwrap().0
        );
        assert!(
            opening.contains(&format!("data-gap=\"{step}\"")),
            "{opening}"
        );
        assert!(before.contains(&format!("gap={step}")), "{before}");
        let body = after.split("</div>").next().unwrap();
        assert_eq!(body.matches("astryx-badge ").count(), 3, "{body}");
        let first = body.find("Step 1").unwrap();
        let second = body.find("Step 2").unwrap();
        let third = body.find("Step 3").unwrap();
        assert!(first < second && second < third, "{body}");
    }
}

#[test]
fn default_root_preserves_child_order_without_inventing_semantics_or_modifiers() {
    let html = render_element(rsx! {
        VStack {
            button { r#type: "button", "First" }
            a { href: "#next", "Second" }
        }
    });
    assert!(html.starts_with("<div "), "{html}");
    assert!(html.contains("data-direction=\"vertical\""), "{html}");
    assert!(
        html.ends_with("<button type=\"button\">First</button><a href=\"#next\">Second</a></div>"),
        "{html}"
    );
    for absent in ["role=", "tabindex=", "aria-", "data-gap=", "data-wrap="] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn native_root_keeps_logical_padding_and_sizing_order() {
    fn app() -> Element {
        rsx! {
            VStack {
                as_element: Callback::new(|props: StackRenderProps| rsx! { nav { ..props.attributes, {props.children} } }),
                id: "topics", dir: "rtl", "aria-label": "Topics",
                padding: SpacingStep::Three, padding_inline: SpacingStep::Two,
                padding_inline_start: SpacingStep::Zero, padding_block_end: SpacingStep::Four,
                style: "width:1px;height:2px;max-width:3px;min-height:4px;color:inherit",
                width: SizeValue::from(240), height: SizeValue::from("7rem"),
                max_width: SizeValue::from("100%"), min_height: SizeValue::from(48),
                a { href: "#summary", "Summary" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.starts_with("<nav "), "{html}");
    assert!(
        html.ends_with("<a href=\"#summary\">Summary</a></nav>"),
        "{html}"
    );
    for expected in [
        "id=\"topics\"",
        "dir=\"rtl\"",
        "aria-label=\"Topics\"",
        "--_stack-padding-inline-start:var(--spacing-0);",
        "--_stack-padding-inline-end:var(--spacing-2);",
        "--_stack-padding-block-start:var(--spacing-3);",
        "--_stack-padding-block-end:var(--spacing-4);",
        "width:1px;height:2px;max-width:3px;min-height:4px;color:inherit;width:240px;height:7rem;max-width:100%;min-height:48px;",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    for absent in [
        "role=",
        "tabindex=",
        "--container-padding-",
        "astryx-stack--scrollable",
    ] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn explicit_axes_and_aliases_accept_every_documented_alignment() {
    for (value, name) in [
        (StackCrossAlignment::Start, "start"),
        (StackCrossAlignment::Center, "center"),
        (StackCrossAlignment::End, "end"),
        (StackCrossAlignment::Stretch, "stretch"),
    ] {
        for html in [
            render_element(rsx! { VStack { h_align: value } }),
            render_element(rsx! { VStack { align: value } }),
        ] {
            assert!(
                html.contains(&format!("astryx-stack--align-{name}")),
                "{html}"
            );
            assert!(!html.contains("astryx-stack--justify-"), "{html}");
        }
    }
    for (value, name) in [
        (StackMainAlignment::Start, "start"),
        (StackMainAlignment::Center, "center"),
        (StackMainAlignment::End, "end"),
        (StackMainAlignment::Between, "between"),
        (StackMainAlignment::Around, "around"),
        (StackMainAlignment::Evenly, "evenly"),
    ] {
        for html in [
            render_element(rsx! { VStack { v_align: value } }),
            render_element(rsx! { VStack { justify: value } }),
        ] {
            assert!(
                html.contains(&format!("astryx-stack--justify-{name}")),
                "{html}"
            );
            assert!(!html.contains("astryx-stack--align-"), "{html}");
        }
    }
}

#[test]
fn explicit_alignment_overrides_every_alias_without_changing_the_other_axis() {
    let cross_values = [
        StackCrossAlignment::Start,
        StackCrossAlignment::Center,
        StackCrossAlignment::End,
        StackCrossAlignment::Stretch,
    ];
    let main_values = [
        StackMainAlignment::Start,
        StackMainAlignment::Center,
        StackMainAlignment::End,
        StackMainAlignment::Between,
        StackMainAlignment::Around,
        StackMainAlignment::Evenly,
    ];
    for cross in cross_values {
        for main in main_values {
            let expected = render_element(rsx! { VStack { h_align: cross, v_align: main } });
            for cross_alias in cross_values {
                // A cross-axis override must leave the main-axis alias effective.
                let actual = render_element(rsx! {
                    VStack { h_align: cross, align: cross_alias, justify: main }
                });
                assert_eq!(actual, expected, "{cross:?} over {cross_alias:?}; {main:?}");
            }
            for main_alias in main_values {
                // A main-axis override must leave the cross-axis alias effective.
                let actual = render_element(rsx! {
                    VStack { v_align: main, justify: main_alias, align: cross }
                });
                assert_eq!(actual, expected, "{main:?} over {main_alias:?}; {cross:?}");
                for cross_alias in cross_values {
                    let actual = render_element(rsx! {
                        VStack {
                            h_align: cross, align: cross_alias,
                            v_align: main, justify: main_alias,
                        }
                    });
                    assert_eq!(actual, expected);
                    assert_eq!(actual.matches("astryx-stack--align-").count(), 1);
                    assert_eq!(actual.matches("astryx-stack--justify-").count(), 1);
                }
            }
        }
    }
}

#[test]
fn omitted_alignment_leaves_native_flex_defaults_without_axis_modifiers() {
    let omitted = render_element(rsx! { VStack {} });
    let absent = render_element(rsx! {
        VStack { h_align: None, align: None, v_align: None, justify: None }
    });
    assert_eq!(omitted, absent);
    assert!(omitted.contains("data-direction=\"vertical\""), "{omitted}");
    for modifier in ["astryx-stack--align-", "astryx-stack--justify-"] {
        assert!(!omitted.contains(modifier), "{omitted}");
    }
}

#[test]
fn omitted_spacing_is_not_the_playground_gap_or_explicit_zero() {
    let omitted = render_element(rsx! { VStack {} });
    let absent = render_element(rsx! {
        VStack { gap: None, padding: None, padding_inline: None, wrap: None }
    });
    assert_eq!(omitted, absent);
    for absent in [
        "data-gap=",
        "--_stack-gap:",
        "--_stack-padding-",
        "data-wrap=",
    ] {
        assert!(!omitted.contains(absent), "{omitted}");
    }
    for html in [
        render_element(rsx! { VStack { gap: SpacingStep::Zero } }),
        render_element(rsx! { VStack { gap: SpacingStep::Two } }),
        render_element(rsx! { VStack { padding: SpacingStep::Zero } }),
        render_element(rsx! { VStack { padding_inline: SpacingStep::Zero } }),
    ] {
        assert_ne!(html, omitted);
    }
}

#[test]
fn every_wrap_matches_vertical_stack_and_omission_has_no_reflection() {
    assert_eq!(
        render_element(rsx! { VStack {} }),
        render_element(rsx! { Stack { direction: StackDirection::Vertical } }),
    );
    for (wrap, name) in [
        (StackWrap::Nowrap, "nowrap"),
        (StackWrap::Wrap, "wrap"),
        (StackWrap::WrapReverse, "wrap-reverse"),
    ] {
        let actual = render_element(rsx! { VStack { wrap } });
        let expected = render_element(rsx! {
            Stack { direction: StackDirection::Vertical, wrap }
        });
        assert_eq!(actual, expected);
        assert!(
            actual.contains(&format!("data-wrap=\"{name}\"")),
            "{actual}"
        );
        assert_eq!(actual.matches("data-wrap=").count(), 1, "{actual}");
    }
}

#[test]
fn inline_padding_overrides_uniform_padding_at_every_spacing_step() {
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
        let (fallback, fallback_token) = if step == SpacingStep::Ten {
            (SpacingStep::Eight, "8")
        } else {
            (SpacingStep::Ten, "10")
        };
        for dir in ["ltr", "rtl"] {
            let html = render_element(rsx! {
                VStack { dir, padding: fallback, padding_inline: step }
            });
            assert_eq!(html.matches("--_stack-padding-").count(), 4, "{html}");
            for (edge, expected) in [
                ("inline-start", token),
                ("inline-end", token),
                ("block-start", fallback_token),
                ("block-end", fallback_token),
            ] {
                assert!(
                    html.contains(&format!(
                        "--_stack-padding-{edge}:var(--spacing-{expected});"
                    )),
                    "{html}"
                );
                assert!(
                    html.contains(&format!("astryx-stack--padding-{edge}")),
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn gap_and_every_padding_prop_accept_the_full_spacing_scale() {
    let edges = ["inline-start", "inline-end", "block-start", "block-end"];
    for (step, name) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0.5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1.5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        let token = name.replace('.', "-");
        let gap = render_element(rsx! { VStack { gap: step } });
        assert!(gap.contains(&format!("data-gap=\"{name}\"")), "{gap}");
        assert!(
            gap.contains(&format!("--_stack-gap:var(--spacing-{token});")),
            "{gap}"
        );

        for (html, expected_edges) in [
            (
                render_element(rsx! { VStack { padding: step } }),
                &edges[..],
            ),
            (
                render_element(rsx! { VStack { padding_inline: step } }),
                &edges[..2],
            ),
            (
                render_element(rsx! { VStack { padding_block: step } }),
                &edges[2..],
            ),
            (
                render_element(rsx! { VStack { padding_inline_start: step } }),
                &edges[0..1],
            ),
            (
                render_element(rsx! { VStack { padding_inline_end: step } }),
                &edges[1..2],
            ),
            (
                render_element(rsx! { VStack { padding_block_start: step } }),
                &edges[2..3],
            ),
            (
                render_element(rsx! { VStack { padding_block_end: step } }),
                &edges[3..4],
            ),
        ] {
            assert_eq!(
                html.matches("--_stack-padding-").count(),
                expected_edges.len(),
                "{html}"
            );
            for edge in expected_edges {
                assert!(
                    html.contains(&format!("--_stack-padding-{edge}:var(--spacing-{token});")),
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn showcase_includes_pinned_card_playground_and_item_composition() {
    let html = render_element(rsx! { VStackExamples {} });
    let composition = |id| {
        let (before_id, after_id) = html.split_once(&format!("id=\"{id}\"")).unwrap();
        let (_, opening_before_id) = before_id.rsplit_once('<').unwrap();
        let (opening_after_id, body) = after_id.split_once('>').unwrap();
        assert!(format!("{opening_before_id}{opening_after_id}").contains("data-gap=\"2\""));
        body.split("<h3>").next().unwrap()
    };
    let playground = composition("v-stack-playground");
    let items = composition("v-stack-with-items");
    for (markup, labels) in [
        (playground, &["Item 1", "Item 2", "Item 3"][..]),
        (items, &["Item 1", "Item 2"][..]),
    ] {
        let mut tail = markup;
        for label in labels {
            (_, tail) = tail.split_once(label).unwrap();
        }
    }
    assert_eq!(
        playground
            .matches("--_card-padding:var(--spacing-3)")
            .count(),
        3,
        "{playground}"
    );
    assert_eq!(items.matches("class=\"astryx-item ").count(), 2, "{items}");
}

#[test]
fn aliases_and_native_root_pass_through_without_extra_semantics() {
    fn app() -> Element {
        rsx! {
            VStack {
                justify: StackMainAlignment::End, align: StackCrossAlignment::Start,
                as_element: Callback::new(|props: StackRenderProps| rsx! { section { ..props.attributes, {props.children} } }),
                "data-test": "caller", "Text"
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.starts_with("<section"));
    for expected in [
        "astryx-stack--vertical",
        "astryx-stack--justify-end",
        "astryx-stack--align-start",
        "data-test=\"caller\"",
        "Text",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    for absent in ["<div", "role=", "tabindex=", "aria-"] {
        assert!(!html.contains(absent), "{html}");
    }
}
