use astryx_dioxus::{
    LayerPlacement, Text, TextColor, TextDisplay, TextJustify, TextSize, TextTag, TextType,
    TextWeight, TextWrap, WordBreak,
};
use dioxus::prelude::*;

#[path = "../examples/showcase/heading.rs"]
mod heading_examples;
#[path = "../examples/showcase/text.rs"]
mod text_examples;

use heading_examples::HeadingExamples;
use text_examples::TextExamples;

fn render_element<F: FnOnce() -> Element + Clone + 'static>(render: F) -> String {
    let mut dom = VirtualDom::new_with_props(|render: F| render(), render);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn example_group<'a>(html: &'a str, id: &str, next_marker: &str) -> &'a str {
    let (_, rest) = html
        .split_once(&format!("id=\"{id}\""))
        .expect("example exists");
    rest.split_once(next_marker).expect("next example exists").0
}

#[test]
fn text_showcase_preserves_pinned_name_samples_and_types() {
    let html = render_element(|| rsx! { TextExamples {} });
    assert!(html.contains(">Text</h3>"), "{html}");
    let group = example_group(&html, "tx-showcase", "<h3");
    for (index, (text_type, sample)) in [
        ("body", "Body: The bulk of content"),
        ("large", "Large: Emphasized content"),
        ("label", "Label: Form and chart labels"),
        ("supporting", "Supporting: Helper text"),
        ("code", "Code: const x = 42;"),
    ]
    .into_iter()
    .enumerate()
    {
        let root = group.split("<span ").nth(index + 1).expect("sample root");
        assert!(
            root.contains(&format!("data-type=\"{text_type}\"")),
            "{root}"
        );
        assert!(root.contains(sample), "{root}");
    }
    assert_eq!(group.matches("data-text-pattern=\"showcase\"").count(), 5);
}

#[test]
fn text_colors_preserves_name_and_accent_not_metadata_active() {
    let html = render_element(|| rsx! { TextExamples {} });
    assert!(html.contains(">Text — Colors</h3>"), "{html}");
    let group = example_group(&html, "tx-colors", "<h3");
    for (index, (color, sample)) in [
        ("primary", "Primary — Default for headings and body text"),
        ("secondary", "Secondary — Supporting details and metadata"),
        (
            "accent",
            "Accent — Links, emphasis, and accent-colored text",
        ),
        ("disabled", "Disabled — Unavailable or inactive content"),
        ("placeholder", "Placeholder — Empty field hints"),
    ]
    .into_iter()
    .enumerate()
    {
        let root = group.split("<span ").nth(index + 1).expect("color root");
        assert!(root.contains("data-type=\"body\""), "{root}");
        assert!(root.contains(&format!("data-color=\"{color}\"")), "{root}");
        assert!(root.contains(sample), "{root}");
    }
    assert_eq!(group.matches("data-text-pattern=\"colors\"").count(), 5);
    assert!(!group.contains("data-color=\"active\""), "{group}");
}

#[test]
fn text_heading_levels_uses_heading_family_for_all_six_native_levels() {
    let html = render_element(|| rsx! { HeadingExamples {} });
    let group = example_group(&html, "text-heading-levels", "<section");
    for level in 1..=6 {
        let root = group
            .split(&format!("<h{level} "))
            .nth(1)
            .expect("native heading");
        let root = root
            .split_once(&format!("</h{level}>"))
            .expect("closed heading")
            .0;
        let classes: Vec<_> = root
            .split_once("class=\"")
            .expect("heading classes")
            .1
            .split_once('"')
            .expect("closed class attribute")
            .0
            .split_whitespace()
            .collect();
        assert!(classes.contains(&"astryx-heading"), "{root}");
        assert!(
            classes.contains(&format!("astryx-heading--level-{level}").as_str()),
            "{root}"
        );
        assert!(root.contains(&format!(">Heading {level}")), "{root}");
        // Heading shares Text modifiers, but must not become a Text root.
        assert!(!classes.contains(&"astryx-text"), "{root}");
    }
}

#[test]
fn inline_body_code_keeps_order_and_default_text_has_no_heading_role() {
    let html = render_element(|| rsx! { TextExamples {} });
    assert!(html.contains(">Text — Inline</h3>"), "{html}");
    let group = example_group(&html, "tx-inline", "<h3");
    assert!(group.contains("data-type=\"body\""), "{group}");
    assert!(group.contains("astryx-text--block"), "{group}");
    assert!(group.contains("astryx-text--inline"), "{group}");
    let before = group.find("Design tokens are ").expect("body prefix");
    let code = group.find("data-type=\"code\"").expect("nested code type");
    let word = group.find("themeable").expect("code content");
    let after = group
        .find(" and shared across every surface.")
        .expect("body suffix");
    assert!(before < code && code < word && word < after, "{group}");
    assert_eq!(group.matches("<span ").count(), 2, "{group}");
    assert!(!group.contains("role=\"heading\""), "{group}");
    assert!(!group.contains("aria-level"), "{group}");
}

#[test]
fn text_types_pattern_preserves_seven_samples_captions_and_decorations() {
    let html = render_element(|| rsx! { TextExamples {} });
    assert!(html.contains(">Text — Types</h3>"), "{html}");
    let group = example_group(&html, "tx-types", "<h3");
    let roots: Vec<_> = group.split("<span ").skip(1).collect();
    assert_eq!(roots.len(), 14, "{group}");
    for (index, (text_type, caption, sample)) in [
        (
            "body",
            "Body text",
            "Body text for paragraphs and general content",
        ),
        (
            "large",
            "Large text",
            "Large text for introductions and callouts",
        ),
        (
            "label",
            "Label text",
            "Label text for form fields and section titles",
        ),
        (
            "supporting",
            "Supporting text",
            "Supporting text for captions and metadata",
        ),
        ("code", "Code text", "const theme = defineTheme({})"),
        (
            "body",
            "Strikethrough",
            "Body text with strikethrough decoration",
        ),
        ("body", "Tabular numbers", "1,234.56  78.90  100,000.00"),
    ]
    .into_iter()
    .enumerate()
    {
        let label = roots[index * 2];
        assert!(label.contains("data-type=\"supporting\""), "{label}");
        assert!(label.contains("data-color=\"secondary\""), "{label}");
        assert!(label.contains(&format!(">{caption}</span>")), "{label}");
        let sample_root = roots[index * 2 + 1];
        assert!(
            sample_root.contains(&format!("data-type=\"{text_type}\"")),
            "{sample_root}"
        );
        assert!(sample_root.contains("astryx-text--block"), "{sample_root}");
        assert!(
            sample_root.contains(&format!(">{sample}</span>")),
            "{sample_root}"
        );
        assert_eq!(
            sample_root.contains("astryx-text--strikethrough"),
            index == 5
        );
        assert_eq!(
            sample_root.contains("astryx-text--tabular-numbers"),
            index == 6
        );
    }
    assert_eq!(group.matches("data-text-pattern=\"types\"").count(), 7);
}

#[test]
fn text_weight_pattern_preserves_four_ordered_body_weights() {
    let html = render_element(|| rsx! { TextExamples {} });
    assert!(html.contains(">Text — Weight</h3>"), "{html}");
    let group = example_group(&html, "tx-weight", "<h3");
    let roots: Vec<_> = group.split("<span ").skip(1).collect();
    assert_eq!(roots.len(), 4, "{group}");
    for (root, (weight, label)) in roots.iter().zip([
        ("normal", "Normal"),
        ("medium", "Medium"),
        ("semibold", "Semibold"),
        ("bold", "Bold"),
    ]) {
        assert!(root.contains("data-type=\"body\""), "{root}");
        assert!(root.contains("astryx-text--block"), "{root}");
        assert!(
            root.contains(&format!("astryx-text--weight-{weight}")),
            "{root}"
        );
        assert!(root.contains(&format!(">{label}</span>")), "{root}");
    }
    assert_eq!(group.matches("data-text-pattern=\"weight\"").count(), 4);
}

#[test]
fn text_truncation_pattern_preserves_constraints_labels_and_full_content() {
    let html = render_element(|| rsx! { TextExamples {} });
    assert!(html.contains(">Text — Truncation</h3>"), "{html}");
    let group = example_group(&html, "tx-truncation", "<h3");
    assert!(group.contains("max-width:300px"), "{group}");
    assert!(group.contains("gap:16px"), "{group}");
    assert_eq!(
        group
            .matches("border:1px solid var(--color-border);padding:8px")
            .count(),
        3
    );
    let roots: Vec<_> = group.split("<span ").skip(1).collect();
    assert_eq!(roots.len(), 6, "{group}");
    for (index, label) in ["1 line", "2 lines", "3 lines"].into_iter().enumerate() {
        let caption = roots[index * 2];
        assert!(caption.contains("data-type=\"supporting\""), "{caption}");
        assert!(caption.contains("data-color=\"secondary\""), "{caption}");
        assert!(caption.contains(&format!(">{label}</span>")), "{caption}");
        let root = roots[index * 2 + 1];
        assert!(root.contains("data-type=\"body\""), "{root}");
        assert!(root.contains("The design system provides a consistent set of typography tokens, spacing scales, and color palettes that ensure every surface in the product feels cohesive regardless of which team built it."), "{root}");
        if index == 0 {
            assert!(root.contains("astryx-text--single-line"), "{root}");
            assert!(root.contains("astryx-text--break-all"), "{root}");
        } else {
            assert!(root.contains("astryx-text--multi-line"), "{root}");
            assert!(root.contains("astryx-text--break-word"), "{root}");
            assert!(
                root.contains(&format!("-webkit-line-clamp:{}", index + 1)),
                "{root}"
            );
        }
    }
    assert_eq!(group.matches("data-text-pattern=\"truncation\"").count(), 3);
}

#[test]
fn wrapping_alignment_and_word_break_cover_clamped_and_unclamped_text() {
    for max_lines in [0, 1, 3] {
        for (justify, alignment) in [
            (TextJustify::Start, None),
            (TextJustify::Center, Some("center")),
            (TextJustify::End, Some("end")),
        ] {
            for (text_wrap, wrapping) in [
                (None, None),
                (Some(TextWrap::Wrap), Some("wrap")),
                (Some(TextWrap::NoWrap), Some("nowrap")),
                (Some(TextWrap::Balance), Some("balance")),
                (Some(TextWrap::Pretty), Some("pretty")),
            ] {
                for (word_break, spelling) in [
                    (
                        None,
                        if max_lines == 1 {
                            "break-all"
                        } else {
                            "break-word"
                        },
                    ),
                    (Some(WordBreak::BreakWord), "break-word"),
                    (Some(WordBreak::BreakAll), "break-all"),
                ] {
                    let html = render_element(move || {
                        rsx! { Text { max_lines, justify, text_wrap, word_break, "Sample" } }
                    });
                    assert_eq!(
                        html.matches("astryx-text--justify-").count(),
                        usize::from(alignment.is_some()),
                        "{html}"
                    );
                    if let Some(alignment) = alignment {
                        assert!(
                            html.contains(&format!("astryx-text--justify-{alignment}")),
                            "{html}"
                        );
                    }
                    assert_eq!(
                        html.matches("astryx-text--wrap-").count(),
                        usize::from(wrapping.is_some()),
                        "{html}"
                    );
                    if let Some(wrapping) = wrapping {
                        assert!(
                            html.contains(&format!("astryx-text--wrap-{wrapping}")),
                            "{html}"
                        );
                    }
                    assert_eq!(
                        html.matches("astryx-text--break-").count(),
                        usize::from(max_lines > 0),
                        "{html}"
                    );
                    if max_lines > 0 {
                        assert!(html.contains(&format!("astryx-text--{spelling}")), "{html}");
                    }
                }
            }
        }
    }
    let html = render_element(|| rsx! { Text { "Default" } });
    assert!(!html.contains("astryx-text--justify-"), "{html}");
    assert!(!html.contains("astryx-text--wrap-"), "{html}");
}

#[test]
fn optical_and_decoration_flags_are_independent_and_default_off() {
    for max_lines in [0, 1, 3] {
        for display in [TextDisplay::Inline, TextDisplay::Block] {
            for has_capsize in [false, true] {
                for has_strikethrough in [false, true] {
                    for has_tabular_numbers in [false, true] {
                        let html = render_element(move || {
                            rsx! { Text { max_lines, display, has_capsize, has_strikethrough, has_tabular_numbers, "123" } }
                        });
                        for (class, enabled) in [
                            ("capsize", has_capsize),
                            ("strikethrough", has_strikethrough),
                            ("tabular-numbers", has_tabular_numbers),
                        ] {
                            assert_eq!(
                                html.contains(&format!("astryx-text--{class}")),
                                enabled,
                                "{html}"
                            );
                        }
                        let expected = match max_lines {
                            1 => "single-line",
                            2.. => "multi-line",
                            _ if has_capsize || display == TextDisplay::Block => "block",
                            _ => "inline",
                        };
                        assert!(html.contains(&format!("astryx-text--{expected}")), "{html}");
                        assert_eq!(
                            html.contains("-webkit-line-clamp:3"),
                            max_lines == 3,
                            "{html}"
                        );
                    }
                }
            }
        }
    }
    let html = render_element(|| rsx! { Text { "Default" } });
    for class in ["capsize", "strikethrough", "tabular-numbers"] {
        assert!(!html.contains(&format!("astryx-text--{class}")), "{html}");
    }
}

#[test]
fn tooltip_defaults_and_all_placements_wait_for_measurement_and_interest() {
    for max_lines in [0, 1, 3] {
        for has_truncate_tooltip in [false, true] {
            for (truncate_tooltip_placement, spelling) in [
                (None, "above"),
                (Some(LayerPlacement::Above), "above"),
                (Some(LayerPlacement::Below), "below"),
                (Some(LayerPlacement::Start), "start"),
                (Some(LayerPlacement::End), "end"),
            ] {
                let html = render_element(move || {
                    rsx! { Text { max_lines, has_truncate_tooltip, truncate_tooltip_placement, "Full text" } }
                });
                assert!(
                    html.contains(&format!("data-astryx-truncation-placement=\"{spelling}\"")),
                    "{html}"
                );
                for eager in [
                    "role=\"tooltip\"",
                    "title=",
                    "aria-describedby=",
                    "tabindex=",
                ] {
                    assert!(!html.contains(eager), "{eager}: {html}");
                }
                assert!(html.contains(">Full text</span>"), "{html}");
            }
        }
    }
    // Omission of the boolean/placement must remain SSR-safe, not infer overflow.
    let html = render_element(|| rsx! { Text { max_lines: 1, "Default tooltip" } });
    assert!(
        html.contains("data-astryx-truncation-placement=\"above\""),
        "{html}"
    );
    assert!(!html.contains("role=\"tooltip\""), "{html}");
}

#[test]
fn text_layout_css_contract_preserves_pinned_declarations_and_capsize_precedence() {
    let css = include_str!("../assets/styles/components/typography-link.css");
    for (suffix, declarations) in [
        (
            "single-line",
            "overflow: hidden; text-overflow: ellipsis; white-space: nowrap; display: block;",
        ),
        (
            "multi-line",
            "overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical;",
        ),
        (
            "break-word",
            "word-break: normal; overflow-wrap: break-word;",
        ),
        ("break-all", "word-break: break-all;"),
        ("wrap-wrap", "text-wrap: wrap;"),
        ("wrap-nowrap", "text-wrap: nowrap;"),
        ("wrap-balance", "text-wrap: balance;"),
        ("wrap-pretty", "text-wrap: pretty;"),
        ("justify-center", "text-align: center;"),
        ("justify-end", "text-align: end;"),
        (
            "capsize",
            "text-box-edge: cap alphabetic; text-box-trim: trim-both; display: block;",
        ),
        ("strikethrough", "text-decoration: line-through;"),
        ("tabular-numbers", "font-variant-numeric: tabular-nums;"),
    ] {
        let selector = format!(".astryx-text--{suffix} {{");
        let rule = css
            .split_once(&selector)
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0
            .trim();
        assert_eq!(rule, declarations, "{selector}");
    }
    assert!(
        css.find(".astryx-text--capsize {").unwrap()
            > css.find(".astryx-text--multi-line {").unwrap()
    );
    // Like the pinned Text.tsx, default start deliberately preserves inherited alignment.
    assert!(!css.contains(".astryx-text--justify-start"));
}

fn text_types() -> [TextType; 10] {
    [
        TextType::BODY,
        TextType::LARGE,
        TextType::LABEL,
        TextType::SUPPORTING,
        TextType::CODE,
        TextType::DISPLAY_1,
        TextType::DISPLAY_2,
        TextType::DISPLAY_3,
        TextType::INHERIT,
        TextType::new("closure-caption").unwrap(),
    ]
}

#[test]
fn every_size_preserves_every_type_and_its_default_color() {
    for text_type in text_types() {
        for (size, spelling) in [
            (TextSize::FourExtraSmall, "4xs"),
            (TextSize::ThreeExtraSmall, "3xs"),
            (TextSize::TwoExtraSmall, "2xs"),
            (TextSize::ExtraSmall, "xsm"),
            (TextSize::Small, "sm"),
            (TextSize::Base, "base"),
            (TextSize::Large, "lg"),
            (TextSize::ExtraLarge, "xl"),
            (TextSize::TwoExtraLarge, "2xl"),
            (TextSize::ThreeExtraLarge, "3xl"),
            (TextSize::FourExtraLarge, "4xl"),
        ] {
            let expected_type = text_type.as_str().to_string();
            let baseline = text_type.baseline().to_string();
            let expected_color = if text_type == TextType::SUPPORTING {
                "secondary"
            } else {
                "primary"
            };
            let text_type = text_type.clone();
            let html = render_element(move || rsx! { Text { text_type, size, "Sample" } });
            for expected in [
                format!("data-type=\"{expected_type}\""),
                format!("astryx-text--type-{baseline}"),
                format!("data-size=\"{spelling}\""),
                format!("astryx-text--size-{spelling}"),
                format!("data-color=\"{expected_color}\""),
                format!("astryx-text--color-{expected_color}"),
            ] {
                assert!(html.contains(&expected), "{expected}: {html}");
            }
            assert!(!html.contains("astryx-text--weight-"), "{html}");
        }
    }
}

#[test]
fn size_rules_only_override_font_size_and_follow_type_rules() {
    // This guards the CSS contract, not raster appearance or computed cascade
    // under arbitrary consumer theme styles.
    let css = include_str!("../assets/styles/components/typography-link.css");
    let last_type = css.find(".astryx-text--type-inherit {").unwrap();
    for (size, token) in [
        ("4xs", "4xs"),
        ("3xs", "3xs"),
        ("2xs", "2xs"),
        ("xsm", "xs"),
        ("sm", "sm"),
        ("base", "base"),
        ("lg", "lg"),
        ("xl", "xl"),
        ("2xl", "2xl"),
        ("3xl", "3xl"),
        ("4xl", "4xl"),
    ] {
        let selector = format!(".astryx-text--size-{size} {{");
        let (before, after) = css.split_once(&selector).unwrap();
        let declarations = after.split_once('}').unwrap().0.trim();
        assert_eq!(
            declarations,
            format!("font-size: var(--font-size-{token});")
        );
        assert!(before.len() > last_type, "{selector} must follow types");
    }
    for text_type in text_types().into_iter().take(8) {
        let name = text_type.as_str();
        let selector = format!(".astryx-text--type-{name} {{");
        let rule = css
            .split_once(&selector)
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        assert!(rule.contains(&format!("line-height: var(--text-{name}-leading);")));
        assert!(rule.contains(&format!("font-weight: var(--text-{name}-weight);")));
        if text_type == TextType::CODE {
            assert!(rule.contains("font-family: var(--font-family-code);"));
        }
    }
}

#[test]
fn explicit_builtin_and_custom_colors_override_all_type_defaults() {
    for text_type in text_types() {
        for (color, spelling, baseline) in [
            (TextColor::PRIMARY, "primary", "primary"),
            (TextColor::SECONDARY, "secondary", "secondary"),
            (TextColor::DISABLED, "disabled", "disabled"),
            (TextColor::PLACEHOLDER, "placeholder", "placeholder"),
            (TextColor::ACCENT, "accent", "accent"),
            (TextColor::INHERIT, "inherit", "inherit"),
            (
                TextColor::new("closure-brand").unwrap(),
                "closure-brand",
                "primary",
            ),
        ] {
            let text_type = text_type.clone();
            let html = render_element(move || rsx! { Text { text_type, color, "Sample" } });
            assert!(
                html.contains(&format!("data-color=\"{spelling}\"")),
                "{html}"
            );
            assert!(
                html.contains(&format!("astryx-text--color-{baseline}")),
                "{html}"
            );
            assert_eq!(html.matches("astryx-text--color-").count(), 1, "{html}");
        }
    }
}

#[test]
fn weight_display_and_tag_are_independent_of_type() {
    for text_type in text_types() {
        for (weight, spelling) in [
            (TextWeight::Normal, "normal"),
            (TextWeight::Medium, "medium"),
            (TextWeight::Semibold, "semibold"),
            (TextWeight::Bold, "bold"),
        ] {
            for (display, display_class) in [
                (TextDisplay::Inline, "inline"),
                (TextDisplay::Block, "block"),
            ] {
                for (tag, element) in [
                    (TextTag::Span, "span"),
                    (TextTag::P, "p"),
                    (TextTag::Div, "div"),
                    (TextTag::Label, "label"),
                ] {
                    let expected_type = text_type.as_str().to_string();
                    let text_type = text_type.clone();
                    let html = render_element(move || {
                        rsx! { Text { text_type, weight, display, tag, "Sample" } }
                    });
                    assert!(html.starts_with(&format!("<{element} ")), "{html}");
                    assert!(html.ends_with(&format!(">Sample</{element}>")), "{html}");
                    assert!(
                        html.contains(&format!("data-type=\"{expected_type}\"")),
                        "{html}"
                    );
                    assert!(
                        html.contains(&format!("astryx-text--weight-{spelling}")),
                        "{html}"
                    );
                    assert!(
                        html.contains(&format!("astryx-text--{display_class}")),
                        "{html}"
                    );
                }
            }
        }
    }
    let html = render_element(|| rsx! { Text { "Default" } });
    assert!(html.starts_with("<span "), "{html}");
    assert!(html.contains("astryx-text--inline"), "{html}");
    assert!(!html.contains("astryx-text--weight-"), "{html}");
}
