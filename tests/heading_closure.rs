use astryx_dioxus::{
    Heading, HeadingLevel, HeadingType, TextDisplay, TextJustify, TextWeight, WordBreak,
};
use dioxus::prelude::*;

fn render(
    level: HeadingLevel,
    heading_type: Option<HeadingType>,
    weight: Option<TextWeight>,
) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(level, heading_type, weight)| {
            rsx! { Heading { level, heading_type, weight, "Heading Ag 123" } }
        },
        (level, heading_type, weight),
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn display_and_word_break_precedence_cover_unclamped_single_and_multiline() {
    for display in [TextDisplay::Inline, TextDisplay::Block] {
        for max_lines in [0_u32, 1, 2] {
            for has_capsize in [false, true] {
                for word_break in [None, Some(WordBreak::BreakAll), Some(WordBreak::BreakWord)] {
                    let mut dom = VirtualDom::new_with_props(
                        |(display, max_lines, has_capsize, word_break)| {
                            rsx! {
                                Heading { level: HeadingLevel::Two, display, max_lines,
                                    has_capsize, word_break, "Title" }
                            }
                        },
                        (display, max_lines, has_capsize, word_break),
                    );
                    dom.rebuild_in_place();
                    let html = dioxus_ssr::render(&dom);
                    let treatment = match max_lines {
                        1 => "single-line",
                        2 => "multi-line",
                        _ if has_capsize || display == TextDisplay::Block => "block",
                        _ => "inline",
                    };
                    for candidate in ["inline", "block", "single-line", "multi-line"] {
                        assert_eq!(
                            html.contains(&format!("astryx-text--{candidate}")),
                            candidate == treatment,
                            "{html}"
                        );
                    }
                    assert_eq!(html.contains("astryx-text--capsize"), has_capsize);
                    for candidate in [WordBreak::BreakAll, WordBreak::BreakWord] {
                        let resolved = word_break.unwrap_or(if max_lines == 1 {
                            WordBreak::BreakAll
                        } else {
                            WordBreak::BreakWord
                        });
                        assert_eq!(
                            html.contains(&format!("astryx-text--{}", candidate.as_str())),
                            max_lines > 0 && candidate == resolved,
                            "{html}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn justify_default_and_explicit_start_do_not_override_inherited_alignment() {
    for justify in [TextJustify::Start, TextJustify::Center, TextJustify::End] {
        let mut dom = VirtualDom::new_with_props(
            |justify| rsx! { Heading { level: HeadingLevel::Two, justify, "Title" } },
            justify,
        );
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(!html.contains("astryx-text--justify-start"));
        for candidate in [TextJustify::Center, TextJustify::End] {
            assert_eq!(
                html.contains(&format!("astryx-text--justify-{}", candidate.as_str())),
                justify == candidate,
                "{html}"
            );
        }
    }
    assert!(!render(HeadingLevel::Two, None, None).contains("astryx-text--justify-"));
}

#[test]
fn all_levels_types_and_weights_preserve_native_semantics_and_override_metadata() {
    let types = [
        None,
        Some(HeadingType::DISPLAY_1),
        Some(HeadingType::DISPLAY_2),
        Some(HeadingType::DISPLAY_3),
        Some(HeadingType::new("closure-hero").unwrap()),
    ];
    let weights = [
        None,
        Some(TextWeight::Normal),
        Some(TextWeight::Medium),
        Some(TextWeight::Semibold),
        Some(TextWeight::Bold),
    ];
    for number in 1..=6 {
        let level = HeadingLevel::try_from(number).unwrap();
        for heading_type in &types {
            for weight in weights {
                let html = render(level, heading_type.clone(), weight);
                assert!(html.starts_with(&format!("<h{number} ")), "{html}");
                assert!(html.ends_with(&format!("Heading Ag 123</h{number}>")));
                assert!(html.contains(&format!("astryx-heading--level-{number}")));
                assert!(!html.contains("aria-level="));
                assert!(!html.contains("role="));
                match heading_type {
                    Some(value) => {
                        let name = value.as_str();
                        assert!(html.contains(&format!("data-type=\"{name}\"")), "{html}");
                        assert_eq!(
                            html.contains(&format!("astryx-text--type-{name}")),
                            name != "closure-hero",
                            "custom theme names must retain the level baseline: {html}"
                        );
                    }
                    None => assert!(!html.contains("data-type=")),
                }
                match weight {
                    Some(value) => {
                        let name = value.as_str();
                        assert!(html.contains(&format!("data-weight=\"{name}\"")), "{html}");
                        assert!(
                            html.contains(&format!("astryx-text--weight-{name}")),
                            "{html}"
                        );
                    }
                    None => assert!(!html.contains("data-weight=")),
                }
            }
        }
    }
}
