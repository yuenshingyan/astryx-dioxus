use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    CitationSource, CitationVariant, HeadingLevel, Markdown, MarkdownDensity, TextDisplay,
};

fn sources() -> HashMap<String, CitationSource> {
    [
        (
            "alpha".to_owned(),
            CitationSource {
                title: Some("Alpha source".to_owned()),
                url: Some("/alpha".to_owned()),
                src: Some("/alpha.svg".to_owned()),
                ..CitationSource::default()
            },
        ),
        (
            "beta".to_owned(),
            CitationSource {
                title: Some("Beta source".to_owned()),
                url: Some("/beta".to_owned()),
                ..CitationSource::default()
            },
        ),
    ]
    .into_iter()
    .collect()
}

#[test]
fn omitted_display_density_and_heading_start_equal_explicit_defaults() {
    let source = "# Title\n\nFirst **paragraph**.\n\nSecond paragraph.";
    let omitted = render_element(rsx! { Markdown { source } });
    let explicit = render_element(rsx! {
        Markdown {
            source,
            display: TextDisplay::Block,
            density: MarkdownDensity::Default,
            heading_level_start: HeadingLevel::One,
        }
    });
    assert_eq!(omitted, explicit);
    assert!(omitted.starts_with("<div "), "{omitted}");
    assert!(omitted.contains("role=\"document\""), "{omitted}");
    assert!(omitted.contains("data-density=\"default\""), "{omitted}");
    assert!(omitted.contains("Title</h1>"), "{omitted}");
    assert_eq!(omitted.matches("role=\"paragraph\"").count(), 2);
}

#[test]
fn both_displays_accept_both_densities_and_inline_parses_only_phrasing() {
    for (density, name) in [
        (MarkdownDensity::Default, "default"),
        (MarkdownDensity::Compact, "compact"),
    ] {
        let block = render_element(rsx! {
            Markdown { source: "# Title\n\n**Body**", density, display: TextDisplay::Block }
        });
        let inline = render_element(rsx! {
            Markdown { source: "# Title\n\n**Body**", density, display: TextDisplay::Inline }
        });
        let density_attribute = format!("data-density=\"{name}\"");
        assert!(block.contains(&density_attribute), "{block}");
        assert!(inline.contains(&density_attribute), "{inline}");
        assert!(block.starts_with("<div "), "{block}");
        assert!(block.contains("Title</h1>"), "{block}");
        assert!(block.contains("role=\"document\""), "{block}");
        assert!(inline.starts_with("<span "), "{inline}");
        assert!(inline.contains("astryx-markdown--inline"), "{inline}");
        assert!(inline.contains("# Title"), "{inline}");
        assert!(inline.contains("Body</strong>"), "{inline}");
        for unexpected in ["<h1", "role=\"document\"", "role=\"paragraph\""] {
            assert!(!inline.contains(unexpected), "{unexpected}: {inline}");
        }
    }
}

#[test]
fn all_six_heading_starts_shift_every_depth_and_clamp_at_h6() {
    let source =
        "# Depth 1\n\n## Depth 2\n\n### Depth 3\n\n#### Depth 4\n\n##### Depth 5\n\n###### Depth 6";
    for start in [
        HeadingLevel::One,
        HeadingLevel::Two,
        HeadingLevel::Three,
        HeadingLevel::Four,
        HeadingLevel::Five,
        HeadingLevel::Six,
    ] {
        let html = render_element(rsx! { Markdown { source, heading_level_start: start } });
        for depth in 1..=6 {
            let level = (depth + start.number() - 1).min(6);
            let closing = format!("Depth {depth}</h{level}>");
            assert!(html.contains(&closing), "missing {closing}: {html}");
        }
        assert_eq!(html.matches("</h").count(), 6, "{html}");
        for level in 1..=6 {
            let expected_count = (1..=6)
                .filter(|depth| (depth + start.number() - 1).min(6) == level)
                .count();
            assert_eq!(
                html.matches(&format!("<h{level} ")).count(),
                expected_count,
                "start {}, h{level}: {html}",
                start.number()
            );
        }
    }
}

#[test]
fn citation_label_default_matches_explicit_label_and_resolves_both_markers() {
    let source = "First [alpha], again 【alpha】, and [missing] 【missing】.";
    let omitted = render_element(rsx! { Markdown { source, sources: sources() } });
    let explicit = render_element(rsx! {
        Markdown { source, sources: sources(), citation_style: CitationVariant::Label }
    });
    assert_eq!(omitted, explicit);
    for (needle, count) in [
        ("data-variant=\"label\"", 2),
        ("role=\"doc-noteref\"", 2),
        ("href=\"/alpha\"", 2),
        ("aria-label=\"Citation 1: Alpha source\"", 2),
        ("data-has-icon=\"true\"", 2),
        ("aria-hidden=\"true\"", 2),
        ("src=\"/alpha.svg\"", 2),
        ("alt=\"\"", 2),
        (">Alpha source</span>", 2),
    ] {
        assert_eq!(
            omitted.matches(needle).count(),
            count,
            "{needle}: {omitted}"
        );
    }
    assert!(omitted.contains("[missing] 【missing】"), "{omitted}");
    assert!(!omitted.contains("data-variant=\"number\""), "{omitted}");
}

#[test]
fn citation_numbers_follow_first_appearance_and_repeat_across_nested_blocks() {
    let html = render_element(rsx! {
        Markdown {
            source: "First 【beta】 then [alpha].\n\n> Again [beta].\n\n| Source |\n| --- |\n| 【alpha】 |",
            sources: sources(), citation_style: CitationVariant::Number,
        }
    });
    assert_eq!(html.matches("data-variant=\"number\"").count(), 4);
    assert_eq!(
        html.matches("aria-label=\"Citation 1: Beta source\"")
            .count(),
        2
    );
    assert_eq!(
        html.matches("aria-label=\"Citation 2: Alpha source\"")
            .count(),
        2
    );
    assert_eq!(html.matches(">1</a>").count(), 2, "{html}");
    assert_eq!(html.matches(">2</a>").count(), 2, "{html}");
    assert_eq!(html.matches("href=\"/beta\"").count(), 2);
    assert_eq!(html.matches("href=\"/alpha\"").count(), 2);
    assert!(!html.contains("<img"), "number badges omit artwork: {html}");
    assert!(!html.contains("astryx-citation__text"), "{html}");
    assert!(html.contains("<blockquote"), "{html}");
    assert!(html.contains("<table"), "{html}");
}

#[test]
fn citation_resolution_is_opt_in_and_does_not_consume_explicit_links_or_code() {
    let source = "[alpha] 【alpha】 [missing] 【missing】";
    let absent = render_element(rsx! { Markdown { source } });
    let empty = render_element(rsx! { Markdown { source, sources: HashMap::new() } });
    assert_eq!(absent, empty);
    assert!(absent.contains(source), "{absent}");
    assert!(!absent.contains("astryx-citation"), "{absent}");

    for display in [TextDisplay::Block, TextDisplay::Inline] {
        let html = render_element(rsx! {
            Markdown {
                source: "[alpha](/explicit) `[alpha] 【beta】` [missing] [alpha] 【beta】",
                sources: sources(), display,
            }
        });
        assert_eq!(html.matches("role=\"doc-noteref\"").count(), 2, "{html}");
        assert_eq!(html.matches("href=\"/explicit\"").count(), 1, "{html}");
        assert!(html.contains("[alpha] 【beta】</code>"), "{html}");
        assert!(html.contains("[missing]"), "{html}");
        assert!(html.contains("Citation 1: Alpha source"), "{html}");
        assert!(html.contains("Citation 2: Beta source"), "{html}");
    }
}
