use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    CitationSource, CitationVariant, HeadingLevel, Markdown, MarkdownAutolink,
    MarkdownCitationRenderProps, MarkdownCodeRenderProps, MarkdownComponents, MarkdownContentAlign,
    MarkdownDensity, MarkdownHeadingRenderProps, MarkdownImageRenderProps, MarkdownLinkRenderProps,
    MarkdownMathRenderProps, SizeValue, Text, TextDisplay, decode_markdown_character_references,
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

#[component]
fn PinnedInlineDocument() -> Element {
    rsx! {
        Text {
            "This description includes "
            Markdown { display: TextDisplay::Inline, source: "`inline code` and **bold text**" }
            "."
        }
    }
}

#[test]
fn pinned_inline_example_embeds_phrasing_markdown_inside_text() {
    // Construct nested component children inside SSR's runtime, not in the test scope.
    let html = render_element(rsx! { PinnedInlineDocument {} });
    assert!(html.contains("astryx-text"), "{html}");
    assert!(html.contains("astryx-markdown--inline"), "{html}");
    assert_eq!(html.matches("<code").count(), 1, "{html}");
    assert_eq!(html.matches("<strong").count(), 1, "{html}");
    assert!(html.contains("inline code</code>"), "{html}");
    assert!(html.contains("bold text</strong>"), "{html}");
    let prefix = html
        .find("This description includes ")
        .expect("Text prefix");
    let markdown = html.find("astryx-markdown--inline").expect("inline root");
    let code = html.find("inline code</code>").expect("code content");
    let bold = html.find("bold text</strong>").expect("strong content");
    let suffix = html.rfind('.').expect("Text suffix");
    assert!(
        prefix < markdown && markdown < code && code < bold && bold < suffix,
        "{html}"
    );
    for unexpected in [
        "role=\"document\"",
        "role=\"paragraph\"",
        "<div",
        "<p",
        "<h1",
    ] {
        assert!(!html.contains(unexpected), "{unexpected}: {html}");
    }
}

#[test]
fn pinned_gfm_example_recognizes_literal_url_email_and_angle_url_in_both_displays() {
    let source = "Visit https://example.com or email contact@example.com. You can also bracket links: <https://docs.example.com>.";
    for display in [TextDisplay::Block, TextDisplay::Inline] {
        let plain = render_element(rsx! { Markdown { source, display } });
        let linked = render_element(rsx! {
            Markdown { source, display, autolink: Some(MarkdownAutolink::Gfm) }
        });
        assert_eq!(plain.matches("<a ").count(), 0, "{plain}");
        assert_eq!(linked.matches("<a ").count(), 3, "{linked}");
        for (destination, label) in [
            ("https://example.com", "https://example.com"),
            ("mailto:contact@example.com", "contact@example.com"),
            ("https://docs.example.com", "https://docs.example.com"),
        ] {
            assert_eq!(
                linked.matches(&format!("href=\"{destination}\"")).count(),
                1,
                "{linked}"
            );
            assert!(linked.contains(&format!(">{label}</a>")), "{linked}");
        }
        assert!(linked.contains("contact@example.com</a>."), "{linked}");
        assert!(linked.contains("https://docs.example.com</a>."), "{linked}");
        assert_eq!(linked.matches("target=\"_blank\"").count(), 2, "{linked}");
        assert_eq!(
            linked.matches("rel=\"noopener noreferrer\"").count(),
            2,
            "{linked}"
        );
    }
}

#[test]
fn no_plugin_line_endings_normalize_without_promoting_soft_breaks() {
    for display in [TextDisplay::Block, TextDisplay::Inline] {
        let lf = render_element(rsx! { Markdown { source: "Alpha\nBeta", display } });
        assert!(lf.contains("Alpha\nBeta"), "{lf}");
        assert!(!lf.contains("<br"), "{lf}");
        for source in ["Alpha\r\nBeta", "Alpha\rBeta"] {
            let normalized = render_element(rsx! { Markdown { source, display } });
            assert_eq!(normalized, lf);
        }
        for source in ["Alpha  \nBeta", "Alpha\\\nBeta"] {
            let hard = render_element(rsx! { Markdown { source, display } });
            assert_eq!(hard.matches("<br").count(), 1, "{hard}");
            assert!(hard.contains("Alpha<br"), "{hard}");
            assert!(hard.contains("Beta"), "{hard}");
        }
    }
}

#[test]
fn no_plugin_blocks_have_no_generated_heading_identity_or_source_stamps() {
    let html = render_element(rsx! {
        Markdown {
            source: "# Repeat\n\n# Repeat\n\nParagraph\ncontinues\n\n> quote\n\n- item\n\n---\n\n```text\nfence\n```\n\n| Header |\n| --- |\n| Cell |",
        }
    });
    assert_eq!(html.matches("Repeat</h1>").count(), 2, "{html}");
    for block in [
        "<h1 ",
        "role=\"paragraph\"",
        "<blockquote",
        "<ul",
        "<hr",
        "astryx-code-block",
        "<table",
    ] {
        assert!(html.contains(block), "{block}: {html}");
    }
    for absent in [
        "data-source-line=",
        "data-source-line-end=",
        "id=\"repeat",
        "href=\"#repeat",
    ] {
        assert!(!html.contains(absent), "{absent}: {html}");
    }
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

#[test]
fn prose_width_and_alignment_defaults_equal_explicit_values() {
    let source = "# Heading\n\nProse\n\n- Item\n\n> Quote\n\n| Header |\n| --- |\n| Cell |\n\n```text\ncode\n```";
    let omitted = render_element(rsx! { Markdown { source } });
    let explicit = render_element(rsx! {
        Markdown { source, content_width: SizeValue::Pixels(680.0), content_align: MarkdownContentAlign::Start }
    });
    assert_eq!(omitted, explicit);
    assert!(omitted.contains("--_markdown-width:680px;"), "{omitted}");
    assert!(
        omitted.contains("data-content-align=\"start\""),
        "{omitted}"
    );
    for width in [SizeValue::Pixels(347.0), SizeValue::from("52ch")] {
        for align in [MarkdownContentAlign::Start, MarkdownContentAlign::Center] {
            let html = render_element(
                rsx! { Markdown { source, content_width: width.clone(), content_align: align } },
            );
            let css = match &width {
                SizeValue::Pixels(_) => "347px",
                _ => "52ch",
            };
            assert!(
                html.contains(&format!("--_markdown-width:{css};")),
                "{html}"
            );
            let alignment = if align == MarkdownContentAlign::Start {
                "start"
            } else {
                "center"
            };
            assert!(
                html.contains(&format!("data-content-align=\"{alignment}\"")),
                "{html}"
            );
            for wide in ["table", "fence"] {
                assert!(
                    html.contains(&format!(
                        "class=\"astryx-markdown__block astryx-markdown__{wide}\""
                    )),
                    "{html}"
                );
                assert!(
                    !html.contains(&format!("astryx-markdown__prose astryx-markdown__{wide}")),
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn autolink_is_opt_in_and_balances_sentence_punctuation() {
    let source = "https://example.com/a_(b)). www.example.org, user@example.org! <https://angle.example/x> <angle@example.org>";
    let omitted = render_element(rsx! { Markdown { source } });
    let explicit_none = render_element(rsx! { Markdown { source, autolink: None } });
    assert_eq!(omitted, explicit_none);
    assert!(!omitted.contains("<a "), "{omitted}");
    assert!(
        omitted.contains("&#60;https://angle.example/x&#62;"),
        "{omitted}"
    );
    let html = render_element(rsx! { Markdown { source, autolink: Some(MarkdownAutolink::Gfm) } });
    assert_eq!(html.matches("<a ").count(), 5, "{html}");
    for href in [
        "https://example.com/a_(b)",
        "http://www.example.org",
        "mailto:user@example.org",
        "https://angle.example/x",
        "mailto:angle@example.org",
    ] {
        assert_eq!(
            html.matches(&format!("href=\"{href}\"")).count(),
            1,
            "{href}: {html}"
        );
    }
    for ending in ["</a>).", "</a>,", "</a>!"] {
        assert!(html.contains(ending), "{ending}: {html}");
    }
}

#[test]
fn autolink_skips_code_existing_links_and_image_alternatives() {
    let html = render_element(rsx! {
        Markdown {
            source: "`https://code.example` [www.label.example](/existing) ![www.alt.example](/image.svg)\n\n```text\nhttps://fence.example\n```\n\n**https://prose.example**",
            autolink: Some(MarkdownAutolink::Gfm),
        }
    });
    assert_eq!(html.matches("<a ").count(), 2, "{html}");
    assert!(html.contains("href=\"/existing\""), "{html}");
    assert!(html.contains("href=\"https://prose.example\""), "{html}");
    assert!(html.contains("alt=\"www.alt.example\""), "{html}");
    assert!(html.contains("https://code.example</code>"), "{html}");
    for forbidden in [
        "href=\"https://code.example",
        "href=\"https://fence.example",
        "href=\"http://www.label.example",
        "href=\"http://www.alt.example",
    ] {
        assert!(!html.contains(forbidden), "{forbidden}: {html}");
    }
}

#[test]
fn commonmark_delimiter_runs_preserve_nesting_and_unmatched_text() {
    for (source, expected) in [
        (
            "*see **bold** more*",
            "<em>see <strong class=\"astryx-markdown__strong\">bold</strong> more</em>",
        ),
        (
            "**see *italic* more**",
            "<strong class=\"astryx-markdown__strong\">see <em>italic</em> more</strong>",
        ),
        (
            "***both***",
            "<strong class=\"astryx-markdown__strong\"><em>both</em></strong>",
        ),
        (
            "****four****",
            "<strong class=\"astryx-markdown__strong\"><strong class=\"astryx-markdown__strong\">four</strong></strong>",
        ),
        ("foo_bar_baz", "foo_bar_baz"),
        ("*unclosed", "*unclosed"),
        ("a**b*c", "a**b*c"),
    ] {
        let html = render_element(rsx! { Markdown { source, display: TextDisplay::Inline } });
        assert!(html.contains(expected), "{source}: {html}");
    }
}

#[test]
fn emphasis_depth_is_capped_and_excess_delimiters_stay_literal() {
    for levels in [99, 100, 101, 150] {
        let markers = "*".repeat(levels * 2);
        let source = format!("{markers}body{markers}");
        let html = render_element(rsx! { Markdown { source, display: TextDisplay::Inline } });
        assert_eq!(
            html.matches("<strong ").count(),
            levels.min(100),
            "levels {levels}"
        );
        assert_eq!(html.matches("</strong>").count(), levels.min(100));
        if levels > 100 {
            let literal = "*".repeat((levels - 100) * 2);
            assert!(html.contains(&format!(">{literal}<strong")), "{html}");
            assert!(
                html.ends_with(&format!("</strong>{literal}</span>")),
                "{html}"
            );
        }
    }
}

#[component]
fn OverrideDocument() -> Element {
    let components = MarkdownComponents {
        code: Some(Callback::new(|props: MarkdownCodeRenderProps| {
            assert_eq!(props.language.as_deref(), Some("diff-rust"));
            assert_eq!(props.code, "**raw**");
            rsx! { pre { "data-part": "code", "{props.code}" } }
        })),
        inline_code: Some(Callback::new(|value: String| {
            assert_eq!(value, "*inline*");
            rsx! { code { "data-part": "inlineCode", "{value}" } }
        })),
        math: Some(Callback::new(|props: MarkdownMathRenderProps| {
            let display = match props.display {
                TextDisplay::Inline => "inline",
                TextDisplay::Block => "block",
            };
            rsx! { span { "data-part": "math", "data-display": display, "{props.value}" } }
        })),
        link: Some(Callback::new(|props: MarkdownLinkRenderProps| {
            assert_eq!(props.href, "/link");
            rsx! { a { "data-part": "link", href: props.href, {props.children} } }
        })),
        heading: Some(Callback::new(|props: MarkdownHeadingRenderProps| {
            assert_eq!(props.level, HeadingLevel::Four);
            rsx! { h4 { "data-part": "heading", {props.children} } }
        })),
        paragraph: Some(Callback::new(
            |children: Element| rsx! { p { "data-part": "paragraph", {children} } },
        )),
        image: Some(Callback::new(|props: MarkdownImageRenderProps| {
            assert_eq!(props.src, "/image.svg");
            assert_eq!(props.alt, "alt");
            rsx! { img { "data-part": "image", src: props.src, alt: props.alt } }
        })),
        blockquote: Some(Callback::new(
            |children: Element| rsx! { blockquote { "data-part": "blockquote", {children} } },
        )),
        hr: Some(Callback::new(|()| rsx! { hr { "data-part": "hr" } })),
        citation: Some(Callback::new(|props: MarkdownCitationRenderProps| {
            assert_eq!(props.number, 1);
            assert!(matches!(props.variant, CitationVariant::Label));
            assert_eq!(props.source.title.as_deref(), Some("Alpha source"));
            rsx! { span { "data-part": "citation", "source {props.number}" } }
        })),
    };
    rsx! {
        Markdown {
            source: "## Heading **bold**\n\nParagraph `*inline*` [label](/link) ![*alt*](/image.svg) [alpha] $x+1$\n\n> quote\n\n---\n\n```diff-rust\n**raw**\n```\n\n$$\ny=2\n$$",
            heading_level_start: HeadingLevel::Three, components, sources: sources(),
        }
    }
}

#[test]
fn every_component_override_receives_parsed_children_or_inert_payload() {
    let html = render_element(rsx! { OverrideDocument {} });
    for part in [
        "code",
        "inlineCode",
        "link",
        "heading",
        "image",
        "blockquote",
        "hr",
        "citation",
    ] {
        assert_eq!(
            html.matches(&format!("data-part=\"{part}\"")).count(),
            1,
            "{part}: {html}"
        );
    }
    assert_eq!(html.matches("data-part=\"paragraph\"").count(), 2, "{html}");
    assert_eq!(html.matches("data-part=\"math\"").count(), 2, "{html}");
    assert!(
        html.contains("data-display=\"inline\">x+1</span>"),
        "{html}"
    );
    assert!(html.contains("data-display=\"block\">y=2</span>"), "{html}");
    for content in [
        "bold</strong>",
        "label</a>",
        "quote</p>",
        "**raw**</pre>",
        "*inline*</code>",
    ] {
        assert!(html.contains(content), "{content}: {html}");
    }
    assert!(!html.contains("astryx-code-block"), "{html}");
    assert!(!html.contains("role=\"doc-noteref\""), "{html}");
}

#[component]
fn DollarParagraphDocument() -> Element {
    let components = MarkdownComponents {
        paragraph: Some(Callback::new(|children: Element| rsx! { p { {children} } })),
        ..MarkdownComponents::default()
    };
    rsx! { Markdown { source: "Inline $x+1$.\n\n$$\ny=2\n$$", components } }
}

#[test]
fn math_requires_its_own_override_and_dollars_otherwise_stay_literal() {
    let source = "Inline $x+1$.\n\n$$\ny=2\n$$";
    for html in [
        render_element(rsx! { Markdown { source } }),
        render_element(rsx! { DollarParagraphDocument {} }),
    ] {
        assert!(html.contains("Inline $x+1$."), "{html}");
        assert!(html.contains("$$\ny=2\n$$"), "{html}");
        assert!(!html.contains("data-part=\"math\""), "{html}");
    }
}

#[test]
fn character_reference_helper_requires_semicolons_and_decodes_one_pass() {
    assert_eq!(
        decode_markdown_character_references("&copy; &#169; &#xA9; &#XA9; &NotEqualTilde;"),
        "© © © © ≂\u{338}"
    );
    let literal = "&copy &#169 &#xA9 &unknown; &#; &#x; &#12345678; &#x1234567;";
    assert_eq!(decode_markdown_character_references(literal), literal);
    assert_eq!(
        decode_markdown_character_references("&#0; &#xD800; &#1114112; &#x1F680;"),
        "� � � 🚀"
    );
    assert_eq!(decode_markdown_character_references("&amp;copy;"), "&copy;");
    // The standalone helper is a text decoder, not a Markdown parser.
    assert_eq!(
        decode_markdown_character_references(r"\&copy; `&copy;`"),
        r"\© `©`"
    );
}

#[test]
fn markdown_callers_protect_escaped_references_and_code_from_decoding() {
    let html = render_element(rsx! {
        Markdown {
            display: TextDisplay::Inline,
            source: r"&copy; &#169; &#xA9; \&copy; \&#169; \&#xA9; `&copy; &#169; &#xA9;`",
        }
    });
    assert!(html.contains("© © ©"), "{html}");
    assert_eq!(html.matches('©').count(), 3, "{html}");
    assert_eq!(html.matches("&#38;copy;").count(), 2, "{html}");
    assert_eq!(html.matches("&#38;#169;").count(), 2, "{html}");
    assert_eq!(html.matches("&#38;#xA9;").count(), 2, "{html}");
    assert!(
        html.contains("&#38;copy; &#38;#169; &#38;#xA9;</code>"),
        "{html}"
    );
}

#[component]
fn InertMathDocument() -> Element {
    let components = MarkdownComponents {
        math: Some(Callback::new(|props: MarkdownMathRenderProps| {
            let label = match props.display {
                TextDisplay::Inline => {
                    assert_eq!(props.value, "<img src=x onerror=alert(1)> &copy; **bold**");
                    "Caller inline math"
                }
                TextDisplay::Block => {
                    assert_eq!(props.value, "<script>alert(2)</script> &#169;");
                    "Caller block math"
                }
            };
            rsx! { span { role: "math", aria_label: label, "{props.value}" } }
        })),
        ..MarkdownComponents::default()
    };
    rsx! {
        Markdown {
            source: "$<img src=x onerror=alert(1)> &copy; **bold**$\n\n$$\n<script>alert(2)</script> &#169;\n$$",
            components,
        }
    }
}

#[test]
fn math_parsing_passes_inert_payload_and_leaves_output_semantics_to_renderer() {
    let html = render_element(rsx! { InertMathDocument {} });
    assert_eq!(html.matches("role=\"math\"").count(), 2, "{html}");
    assert!(html.contains("aria-label=\"Caller inline math\""), "{html}");
    assert!(html.contains("aria-label=\"Caller block math\""), "{html}");
    assert!(
        html.contains("&#60;img src=x onerror=alert(1)&#62; &#38;copy; **bold**"),
        "{html}"
    );
    assert!(
        html.contains("&#60;script&#62;alert(2)&#60;/script&#62; &#38;#169;"),
        "{html}"
    );
    for unexpected in ["<img", "<script", "<strong", "tabindex=", "id=", "<math"] {
        assert!(!html.contains(unexpected), "{unexpected}: {html}");
    }
}

#[test]
fn unknown_fence_uses_literal_copyable_code_block_without_semantic_execution() {
    let html = render_element(rsx! {
        Markdown { source: "```semantic-diagram\n<script>alert(1)</script> &copy;\n```" }
    });
    assert!(html.contains("astryx-code-block"), "{html}");
    assert!(html.contains("Copy code"), "{html}");
    assert!(html.contains("<button"), "{html}");
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains('©'), "{html}");
}

#[component]
fn PinnedMermaidCodeOverride() -> Element {
    let components = MarkdownComponents {
        code: Some(Callback::new(|props: MarkdownCodeRenderProps| {
            assert_eq!(props.language.as_deref(), Some("mermaid"));
            assert_eq!(props.code, "graph LR; A-->B");
            rsx! { pre { "data-part": "ordinary-code-override", "{props.code}" } }
        })),
        ..MarkdownComponents::default()
    };
    rsx! {
        Markdown {
            source: "```mermaid Checkout flow\ngraph LR; A-->B\n```",
            components,
        }
    }
}

#[test]
fn pinned_semantic_fence_input_reaches_only_the_ordinary_code_override() {
    // This is existing code-renderer coverage, not semantic extension/toText coverage.
    let html = render_element(rsx! { PinnedMermaidCodeOverride {} });
    assert_eq!(
        html.matches("data-part=\"ordinary-code-override\"").count(),
        1,
        "{html}"
    );
    assert!(html.contains("graph LR; A--&#62;B</pre>"), "{html}");
    assert!(!html.contains("astryx-code-block"), "{html}");
    assert!(!html.contains("Checkout flow"), "{html}");
}

#[test]
fn pinned_frontmatter_input_is_not_removed_without_a_plugin() {
    // Keep opt-out behavior distinct from the still-missing typed metadata helper.
    let html = render_element(rsx! {
        Markdown { source: "---\ntitle: Release notes\ndraft: true\n---\n# Shipped" }
    });
    assert_eq!(html.matches("<hr").count(), 2, "{html}");
    assert!(html.contains("title: Release notes\ndraft: true"), "{html}");
    assert!(html.contains("Shipped</h1>"), "{html}");
}

#[test]
fn pinned_remark_rename_input_keeps_authored_text_without_a_plugin() {
    let html = render_element(rsx! { Markdown { source: "# Astryx release notes" } });
    assert!(html.contains("Astryx release notes</h1>"), "{html}");
    assert!(!html.contains("Astryx Design"), "{html}");
}

#[test]
fn pinned_entity_example_is_literal_without_inline_plugins() {
    // Opt-out coverage only: the prose-replacement plugin API is not ported.
    let html = render_element(rsx! {
        Markdown { source: "See DOC-2048. Inline code stays plain: `DOC-9999`." }
    });
    assert!(
        html.contains("See DOC-2048. Inline code stays plain:"),
        "{html}"
    );
    assert!(html.contains("DOC-9999</code>"), "{html}");
    assert_eq!(html.matches("<a ").count(), 0, "{html}");
}

#[component]
fn PinnedMathRendererDocument() -> Element {
    let components = MarkdownComponents {
        math: Some(Callback::new(
            |props: MarkdownMathRenderProps| match props.display {
                TextDisplay::Inline => {
                    assert_eq!(props.value, "x_1 + y");
                    rsx! {
                        math { "aria-label": "x subscript 1 plus y",
                            msub { mi { "x" } mn { "1" } }
                            mo { "+" }
                            mi { "y" }
                        }
                    }
                }
                TextDisplay::Block => {
                    assert_eq!(props.value, "\\sum_i x_i");
                    rsx! {
                        math { "display": "block", "aria-label": "Sum over i of x subscript i",
                            munder { mo { "∑" } mi { "i" } }
                            msub { mi { "x" } mi { "i" } }
                        }
                    }
                }
            },
        )),
        ..MarkdownComponents::default()
    };
    rsx! {
        Markdown {
            source: "Inline $x_1 + y$ and display math:\n\n$$\n\\sum_i x_i\n$$",
            components,
        }
    }
}

#[test]
fn pinned_math_renderer_typesets_inline_and_block_with_caller_accessible_names() {
    let html = render_element(rsx! { PinnedMathRendererDocument {} });
    assert_eq!(html.matches("<math ").count(), 2, "{html}");
    assert_eq!(html.matches("display=\"block\"").count(), 1, "{html}");
    assert_eq!(
        html.matches("aria-label=\"x subscript 1 plus y\"").count(),
        1,
        "{html}"
    );
    assert_eq!(
        html.matches("aria-label=\"Sum over i of x subscript i\"")
            .count(),
        1,
        "{html}"
    );
    assert!(
        html.contains("<msub><mi>x</mi><mn>1</mn></msub><mo>+</mo><mi>y</mi>"),
        "{html}"
    );
    assert!(
        html.contains("<munder><mo>∑</mo><mi>i</mi></munder><msub><mi>x</mi><mi>i</mi></msub>"),
        "{html}"
    );
    assert!(
        html.find("x subscript 1 plus y") < html.find("Sum over i"),
        "{html}"
    );
    for unexpected in ["$", "\\sum", "<script", "tabindex="] {
        assert!(!html.contains(unexpected), "{unexpected}: {html}");
    }
}

#[test]
fn pinned_cited_content_resolves_repeated_external_chips_and_omits_unused_source() {
    let source = "## Tokyo Overview\n\nTokyo is the capital of Japan with a population of over 14 million[abc1].\nIt's the most populous metropolitan area in the world[def2][ghi3].\n\n### Key Facts\n\n- Population: 13.96 million (city proper)[abc1]\n- Metro area: 37.4 million[def2]\n- GDP: $1.93 trillion[jkl4]";
    let sources = [
        (
            "abc1",
            "Tokyo - Wikipedia",
            "https://en.wikipedia.org/wiki/Tokyo",
            Some("https://en.wikipedia.org/favicon.ico"),
        ),
        (
            "def2",
            "Japan Statistics Bureau - Population",
            "https://www.stat.go.jp/english/",
            None,
        ),
        (
            "ghi3",
            "World Population Review",
            "https://worldpopulationreview.com/world-cities/tokyo-population",
            None,
        ),
        (
            "jkl4",
            "Reuters — Tokyo GDP",
            "https://www.reuters.com/markets/",
            Some("https://www.reuters.com/favicon.ico"),
        ),
        (
            "mno5",
            "UN Urbanization Prospects",
            "https://population.un.org/wup/",
            None,
        ),
    ]
    .into_iter()
    .map(|(id, title, url, src)| {
        (
            id.to_owned(),
            CitationSource {
                title: Some(title.to_owned()),
                url: Some(url.to_owned()),
                src: src.map(str::to_owned),
                ..CitationSource::default()
            },
        )
    })
    .collect::<HashMap<_, _>>();
    let html = render_element(rsx! {
        Markdown { source, sources, density: MarkdownDensity::Compact,
            heading_level_start: HeadingLevel::Three }
    });
    // Nested List components also declare density; check only the Markdown root.
    let root = html.split_once('>').expect("Markdown opening tag").0;
    assert!(root.starts_with("<div "), "{html}");
    assert!(root.contains("role=\"document\""), "{html}");
    assert_eq!(
        root.matches("data-density=\"compact\"").count(),
        1,
        "{html}"
    );
    for (needle, count) in [
        ("Tokyo Overview</h4>", 1),
        ("Key Facts</h5>", 1),
        ("data-variant=\"label\"", 6),
        ("role=\"doc-noteref\"", 6),
        ("target=\"_blank\"", 6),
        ("rel=\"noopener noreferrer\"", 6),
        ("href=\"https://en.wikipedia.org/wiki/Tokyo\"", 2),
        ("href=\"https://www.stat.go.jp/english/\"", 2),
        (
            "href=\"https://worldpopulationreview.com/world-cities/tokyo-population\"",
            1,
        ),
        ("href=\"https://www.reuters.com/markets/\"", 1),
        ("aria-label=\"Citation 1: Tokyo - Wikipedia\"", 2),
        (
            "aria-label=\"Citation 2: Japan Statistics Bureau - Population\"",
            2,
        ),
        ("aria-label=\"Citation 3: World Population Review\"", 1),
        ("aria-label=\"Citation 4: Reuters — Tokyo GDP\"", 1),
        ("src=\"https://en.wikipedia.org/favicon.ico\"", 2),
        ("src=\"https://www.reuters.com/favicon.ico\"", 1),
    ] {
        assert_eq!(html.matches(needle).count(), count, "{needle}: {html}");
    }
    assert!(html.contains("$1.93 trillion"), "{html}");
    for unexpected in [
        "[abc1]",
        "[def2]",
        "[ghi3]",
        "[jkl4]",
        "UN Urbanization",
        "population.un.org",
        "<math",
    ] {
        assert!(!html.contains(unexpected), "{unexpected}: {html}");
    }
}

#[test]
fn pinned_compact_ai_response_selects_compact_and_shifts_heading_without_losing_content() {
    let source = "## Design Tokens\n\nTokens are the **shared language** between design and code.\n\n```typescript\nconst tokens = {\n  primary: '#0066FF',\n  spacing: '8px',\n};\n```\n\n- **Composable** — small pieces\n- **Accessible** — built-in a11y\n\n> Opinionated enough for consistency, *flexible* enough for edge cases.";
    let compact = render_element(rsx! {
        Markdown { source, density: MarkdownDensity::Compact, heading_level_start: HeadingLevel::Three }
    });
    let default = render_element(rsx! { Markdown { source } });
    assert!(compact.contains("data-density=\"compact\""), "{compact}");
    assert!(compact.contains("Design Tokens</h4>"), "{compact}");
    assert!(default.contains("data-density=\"default\""), "{default}");
    assert!(default.contains("Design Tokens</h2>"), "{default}");
    for html in [&compact, &default] {
        for expected in [
            "shared language</strong>",
            "Composable</strong>",
            "Accessible</strong>",
            "<em>flexible</em>",
            "astryx-code-block",
            "Copy code",
            "<ul",
            "<blockquote",
        ] {
            assert!(html.contains(expected), "{expected}: {html}");
        }
        assert_eq!(html.matches("<li ").count(), 2, "{html}");
    }
    // Prop dispatch is not evidence of computed spacing or visual parity.
}

#[test]
fn pinned_data_table_preserves_comparison_cells_column_alignment_and_scroll_owner() {
    let source = include_str!("fixtures/markdown-closure/data-table.md");
    let html = render_element(rsx! { Markdown { source } });
    assert!(html.contains("Comparison Table</h2>"), "{html}");
    for (needle, count) in [
        ("<table ", 1),
        ("<thead", 1),
        ("<tbody", 1),
        ("<tr ", 5),
        ("<th ", 4),
        ("scope=\"col\"", 4),
        ("<td ", 16),
        ("data-cell-align=\"start\"", 5),
        ("data-cell-align=\"center\"", 10),
        ("data-cell-align=\"end\"", 5),
        ("data-astryx-scroll-viewport=", 1),
    ] {
        assert_eq!(html.matches(needle).count(), count, "{needle}: {html}");
    }
    let header = html
        .split_once("<thead")
        .expect("table header")
        .1
        .split_once("</thead>")
        .expect("header end")
        .0;
    let mut last = 0;
    for label in ["Feature", "React", "Vue", "Svelte"] {
        let position = header.find(&format!("{label}</th>")).expect("header label");
        assert!(position > last, "{header}");
        last = position;
    }
    let body = html
        .split_once("<tbody")
        .expect("table body")
        .1
        .split_once("</tbody>")
        .expect("body end")
        .0;
    let rows: Vec<_> = body.split("<tr ").skip(1).collect();
    assert_eq!(rows.len(), 4, "{body}");
    for (row, expected) in rows.iter().zip([
        ["Virtual DOM", "Yes", "Yes", "No"],
        ["Bundle Size", "~40KB", "~30KB", "~2KB"],
        ["TypeScript", "Native", "Plugin", "Native"],
        ["Learning Curve", "Medium", "Easy", "Easy"],
    ]) {
        let cells: Vec<_> = row.split("<td ").skip(1).collect();
        assert_eq!(cells.len(), 4, "{row}");
        for (cell, label) in cells.iter().zip(expected) {
            assert!(cell.contains(&format!(">{label}</td>")), "{cell}");
        }
    }
    assert!(html.contains("data-dividers=\"grid\""), "{html}");
    assert!(html.contains("data-text-overflow=\"wrap\""), "{html}");
}

#[test]
fn pinned_rich_content_preserves_headings_inline_styles_fence_and_read_only_tasks() {
    let source = include_str!("fixtures/markdown-closure/rich-content.md");
    let html = render_element(rsx! { Markdown { source } });
    for needle in [
        "Markdown Demo</h1>",
        "Features</h2>",
        "markdown</strong>",
        "<em>Astryx</em>",
        "Bold</strong>",
        "<em>italic</em>",
        "code</code>",
        "href=\"https://example.com\"",
        "target=\"_blank\"",
        "rel=\"noopener noreferrer\"",
        "Links</a>",
        "astryx-code-block",
        "Copy code",
        "Parser",
        "Stories",
    ] {
        assert!(html.contains(needle), "{needle}: {html}");
    }
    assert_eq!(html.matches("<h1 ").count(), 1, "{html}");
    assert_eq!(html.matches("<h2 ").count(), 1, "{html}");
    assert_eq!(html.matches("<a ").count(), 1, "{html}");
    let inputs: Vec<_> = html
        .split("<input ")
        .skip(1)
        .map(|tail| tail.split_once('>').expect("input tag").0)
        .collect();
    assert_eq!(inputs.len(), 2, "{html}");
    for (input, state) in inputs.iter().zip(["true", "false"]) {
        assert!(input.contains("type=\"checkbox\""), "{input}");
        assert!(input.contains("aria-readonly=\"true\""), "{input}");
        assert!(
            input.contains(&format!("data-checked=\"{state}\"")),
            "{input}"
        );
    }
    // The catalog advertises tables/quotes, but this exact pinned template has neither.
    assert!(!html.contains("<table"), "{html}");
    assert!(!html.contains("<blockquote"), "{html}");
}

#[component]
fn PinnedRichFencePayload() -> Element {
    let components = MarkdownComponents {
        code: Some(Callback::new(|props: MarkdownCodeRenderProps| {
            assert_eq!(props.language.as_deref(), Some("typescript"));
            assert_eq!(props.code, "interface User {name: string;}");
            rsx! { pre { "data-part": "pinned-rich-fence", "{props.code}" } }
        })),
        ..MarkdownComponents::default()
    };
    rsx! { Markdown { source: include_str!("fixtures/markdown-closure/rich-content.md"), components } }
}

#[test]
fn rich_content_catalog_vocabulary_adds_table_and_quote_without_losing_tasks_or_code() {
    let source = format!(
        "{}\n\n| Feature | Status |\n| --- | --- |\n| Parser | Ready |\n\n> Quoted **guidance**.",
        include_str!("fixtures/markdown-closure/rich-content.md")
    );
    let html = render_element(rsx! { Markdown { source } });
    for needle in [
        "Markdown Demo</h1>",
        "Features</h2>",
        "<ul",
        "astryx-code-block",
        "Parser</td>",
        "Ready</td>",
        "<blockquote",
        "guidance</strong>",
    ] {
        assert!(html.contains(needle), "{needle}: {html}");
    }
    assert_eq!(html.matches("type=\"checkbox\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-readonly=\"true\"").count(), 2, "{html}");
    let payload = render_element(rsx! { PinnedRichFencePayload {} });
    assert_eq!(
        payload.matches("data-part=\"pinned-rich-fence\"").count(),
        1,
        "{payload}"
    );
    assert!(
        payload.contains("interface User {name: string;}</pre>"),
        "{payload}"
    );
}

#[test]
fn pinned_showcase_preserves_rich_prose_list_order_link_safety_and_quote() {
    let source = include_str!("fixtures/markdown-closure/showcase.md");
    let html = render_element(rsx! { Markdown { source } });
    for needle in [
        "Markdown Demo</h1>",
        "Features</h2>",
        "markdown</strong>",
        "<em>design-system-consistent</em>",
        "Bold</strong>",
        "<em>italic</em>",
        "strikethrough</del>",
        "href=\"https://example.com\"",
        "target=\"_blank\"",
        "rel=\"noopener noreferrer\"",
        "Links</a>",
    ] {
        assert!(html.contains(needle), "{needle}: {html}");
    }
    assert_eq!(html.matches("<ul ").count(), 1, "{html}");
    assert_eq!(html.matches("<li ").count(), 3, "{html}");
    assert_eq!(html.matches("<a ").count(), 1, "{html}");
    let scale = html
        .find("Headings mapped to the Astryx type scale")
        .expect("first item");
    let bold = html.find("Bold</strong>").expect("second item");
    let link = html.find("Links</a>").expect("third item");
    let quote = html
        .split_once("<blockquote")
        .expect("quote")
        .1
        .split_once("</blockquote>")
        .expect("quote end")
        .0;
    assert!(scale < bold && bold < link, "{html}");
    assert!(quote.contains("Block quote indented text"), "{quote}");
    for absent in ["<table", "type=\"checkbox\"", "astryx-code-block"] {
        assert!(!html.contains(absent), "{absent}: {html}");
    }
}

#[test]
fn required_source_renders_the_assigned_document_vocabulary() {
    let html = render_element(rsx! {
        Markdown {
            source: "# Title\n\nParagraph **strong** and *emphasis* with `inline` [link](/guide) ![alt](/picture.svg) [alpha].\n\n- ordinary\n\n1. ordered\n\n- [x] done\n- [ ] pending\n\n| Head |\n| --- |\n| cell |\n\n> quotation\n\n---\n\n```text\nfenced\n```",
            sources: sources(),
        }
    });
    for expected in [
        "Title</h1>",
        "role=\"paragraph\"",
        "strong</strong>",
        "<em>emphasis</em>",
        "inline</code>",
        "href=\"/guide\"",
        "src=\"/picture.svg\"",
        "alt=\"alt\"",
        "role=\"doc-noteref\"",
        "<ul",
        "<ol",
        "<li",
        "<table",
        "Head</th>",
        "cell</td>",
        "<blockquote",
        "<hr",
        "astryx-code-block",
    ] {
        assert!(html.contains(expected), "{expected}: {html}");
    }
    assert_eq!(html.matches("type=\"checkbox\"").count(), 2, "{html}");
    assert!(html.contains("data-checked=\"true\""), "{html}");
    assert!(html.contains("aria-readonly=\"true\""), "{html}");
}
