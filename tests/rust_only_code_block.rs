use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CodeBlockHighlightMode, CodeBlockOptions, CodeBlockProps, CodeBlockWithOptions, CodeToken,
    CodeTokenKind, SyntaxColor, SyntaxThemeDefinition, SyntaxTokenValue,
};

#[test]
fn range_preference_keeps_unicode_tokens_and_disclosure_renderable_without_browser_apis() {
    for is_diff in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |is_diff: bool| {
                let tokenizer = Callback::new(move |(source, language): (String, String)| {
                    assert_eq!(language, "custom");
                    assert_eq!(source, if is_diff { "😀 𐐷" } else { "😀 𐐷\n" });
                    let start = source.find('𐐷').expect("original astral code point");
                    vec![CodeToken {
                        kind: CodeTokenKind::Keyword,
                        range: start..start + '𐐷'.len_utf8(),
                    }]
                });
                rsx! {
                    CodeBlockWithOptions {
                        language: "custom",
                        block: CodeBlockProps::builder()
                            .code(if is_diff { "+😀 𐐷\n" } else { "😀 𐐷\n" })
                            .is_diff(is_diff)
                            .title("Excerpt".to_owned())
                            .is_collapsible(true)
                            .collapsible_threshold(1_usize)
                            .copy_label("Copy excerpt")
                            .build(),
                        options: CodeBlockOptions {
                            tokenizer: Some(tokenizer),
                            highlight_mode: CodeBlockHighlightMode::Ranges,
                            ..Default::default()
                        },
                    }
                }
            },
            is_diff,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let (_, rest) = html
            .split_once("aria-controls=\"")
            .expect("disclosure target");
        let (id, _) = rest.split_once('"').expect("disclosure target ID");
        let (_, pre) = html.split_once("<pre").expect("code viewport");
        let (pre, _) = pre.split_once('>').expect("viewport opening tag");
        assert!(pre.contains(&format!("id=\"{id}\"")), "{html}");
        // Public main keeps each newline outside the dir=auto source span.
        for expected in [
            "aria-expanded=\"true\"",
            "aria-label=\"Copy excerpt\"",
            "data-code-block-status",
            "data-code-block-error",
            "role=\"status\"",
            "role=\"alert\"",
            "😀 <span data-syntax-token=\"keyword\">𐐷</span></span>\n",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        assert_eq!(html.contains("data-diff=\"added\""), is_diff, "{html}");
        assert!(!html.contains("data-syntax-ranges"), "{html}");
    }
}

#[test]
fn paired_syntax_palette_is_scoped_to_the_code_block_that_requests_it() {
    let mut dom = VirtualDom::new(|| {
        let theme = SyntaxThemeDefinition::new(
            "paired",
            std::array::from_fn(|_| SyntaxTokenValue::LightDark {
                light: SyntaxColor::new("#123").expect("valid light color"),
                dark: SyntaxColor::new("#456").expect("valid dark color"),
            }),
        );
        rsx! {
            div { id: "themed",
                CodeBlockWithOptions {
                    language: "ts",
                    block: CodeBlockProps::builder().code("let inside = 1;").build(),
                    options: CodeBlockOptions { syntax_theme: Some(theme), ..Default::default() },
                }
            }
            div { id: "unthemed",
                CodeBlockWithOptions {
                    language: "ts",
                    block: CodeBlockProps::builder().code("let outside = 2;").build(),
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (themed, unthemed) = html.split_once("id=\"unthemed\"").expect("sibling block");
    assert!(
        themed.contains("data-astryx-syntax-theme=\"paired\""),
        "{html}"
    );
    assert!(
        themed.contains("--color-syntax-keyword:light-dark(#123, #456);"),
        "{html}"
    );
    assert!(!unthemed.contains("data-astryx-syntax-theme"), "{html}");
    assert!(!unthemed.contains("--color-syntax-keyword"), "{html}");
    for block in [themed, unthemed] {
        assert!(
            block.contains("data-syntax-token=\"keyword\">let</span>"),
            "{block}"
        );
    }
}
