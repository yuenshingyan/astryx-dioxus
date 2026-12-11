use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CodeBlock, CodeBlockContainer, CodeBlockHighlightMode, CodeBlockOptions, CodeBlockProps,
    CodeBlockSize, CodeBlockWithLanguage, CodeBlockWithOptions, CodeToken, CodeTokenKind,
    create_code_language,
};

#[test]
fn default_flags_and_plaintext_label_are_independently_observable() {
    let props = CodeBlockProps::builder().code("plain").build();
    assert_eq!(props.start_line_number, 1);
    assert!(!props.has_line_numbers);
    assert!(props.has_copy_button);
    assert!(!props.is_wrapped);
    assert!(!props.is_diff);
    assert!(!props.is_collapsible);
    assert!(props.title.is_none());

    for language in ["plaintext", "ts"] {
        let mut dom = VirtualDom::new_with_props(
            |language: String| {
                rsx! {
                    CodeBlockWithLanguage {
                        language,
                        block: CodeBlockProps::builder().code("const x = 1;").build(),
                    }
                }
            },
            language.to_owned(),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(html.contains("astryx-code-block__header"), language == "ts");
        assert_eq!(
            html.matches("aria-label=\"Copy code\"").count(),
            1,
            "{html}"
        );
        assert!(html.contains("data-wrapped=\"false\""), "{html}");
        assert!(!html.contains("data-number="), "{html}");
        assert!(!html.contains("data-diff="), "{html}");
        assert!(!html.contains("aria-expanded="), "{html}");
        if language == "ts" {
            assert!(html.contains(">ts</span>"), "{html}");
        }
    }
}

#[test]
fn highlights_use_clamped_file_coordinates_with_or_without_a_gutter_and_diff() {
    for start in [0, 1, 40] {
        for has_line_numbers in [false, true] {
            for is_diff in [false, true] {
                let mut dom = VirtualDom::new_with_props(
                    |(start, has_line_numbers, is_diff): (u32, bool, bool)| {
                        let first = start.max(1);
                        rsx! {
                            CodeBlock {
                                code: if is_diff { "-old\n+new\n context\n" } else { "old\nnew\ncontext\n" },
                                title: "excerpt.txt",
                                start_line_number: start,
                                has_line_numbers,
                                is_diff,
                                highlight_lines: vec![0, first - 1, first + 1, first + 1, first + 3, u32::MAX],
                            }
                        }
                    },
                    (start, has_line_numbers, is_diff),
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                assert!(html.contains("excerpt.txt"), "{html}");
                let rows: Vec<_> = html
                    .split("class=\"astryx-code-block__line\"")
                    .skip(1)
                    .collect();
                assert_eq!(rows.len(), 3, "{html}");
                assert_eq!(
                    html.matches("data-highlighted=\"true\"").count(),
                    1,
                    "{html}"
                );
                assert_eq!(
                    html.matches("data-number=").count(),
                    if has_line_numbers { 3 } else { 0 }
                );
                for (index, row) in rows.iter().enumerate() {
                    assert_eq!(
                        row.contains("data-highlighted=\"true\""),
                        index == 1,
                        "{row}"
                    );
                    if has_line_numbers {
                        let number = start.max(1) + index as u32;
                        assert!(row.contains(&format!("data-number=\"{number}\"")), "{row}");
                    }
                    if is_diff {
                        let kind = ["removed", "added", "context"][index];
                        assert!(row.contains(&format!("data-diff=\"{kind}\"")), "{row}");
                    }
                }
            }
        }
    }
}

#[test]
fn legacy_tokenizer_overrides_builtin_grammar_and_receives_marker_free_diff() {
    for is_diff in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |is_diff| {
                let tokenizer = Callback::new(move |(source, language): (String, String)| {
                    assert_eq!(language, "ts");
                    assert_eq!(
                        source,
                        if is_diff {
                            "\n\n\nconst x = 1;\nconst x = 2;\nconst x = 3;"
                        } else {
                            "const x = 1;"
                        }
                    );
                    Vec::new()
                });
                rsx! {
                    CodeBlockWithOptions {
                        language: "ts",
                        block: CodeBlockProps::builder()
                            .code(if is_diff { "--- a/file\n+++ b/file\n@@ -1 +1 @@\n-const x = 1;\n+const x = 2;\n const x = 3;" } else { "const x = 1;" })
                            .is_diff(is_diff).build(),
                        options: CodeBlockOptions { tokenizer: Some(tokenizer), ..Default::default() },
                    }
                }
            },
            is_diff,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            !html.contains("data-syntax-token="),
            "legacy callback must replace the built-in grammar: {html}"
        );
        assert!(html.contains("const x = 1;"), "{html}");
        if is_diff {
            assert_eq!(html.matches("data-diff=\"header\"").count(), 3, "{html}");
            assert!(
                html.contains("--- a/file")
                    && html.contains("+++ b/file")
                    && html.contains("@@ -1 +1 @@"),
                "{html}"
            );
            assert!(html.contains(">ts diff</span>"), "{html}");
        }
    }
}

#[test]
fn presentation_and_highlight_mode_matrix_preserves_server_source_and_tokens() {
    assert_eq!(CodeBlockSize::default(), CodeBlockSize::Medium);
    assert_eq!(CodeBlockContainer::default(), CodeBlockContainer::Card);
    assert_eq!(
        CodeBlockHighlightMode::default(),
        CodeBlockHighlightMode::Auto
    );

    for (size, size_attribute) in [(CodeBlockSize::Small, "sm"), (CodeBlockSize::Medium, "md")] {
        for (container, container_attribute) in [
            (CodeBlockContainer::Card, "card"),
            (CodeBlockContainer::Section, "section"),
        ] {
            for highlight_mode in [
                CodeBlockHighlightMode::Auto,
                CodeBlockHighlightMode::Ranges,
                CodeBlockHighlightMode::Spans,
            ] {
                let mut dom = VirtualDom::new_with_props(
                    |options| {
                        rsx! {
                            CodeBlockWithOptions {
                                language: "ts",
                                block: CodeBlockProps::builder().code("const π = 3;")
                                    .has_copy_button(false).build(),
                                options,
                            }
                        }
                    },
                    CodeBlockOptions {
                        size,
                        container,
                        highlight_mode,
                        ..Default::default()
                    },
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                assert!(
                    html.contains(&format!("data-size=\"{size_attribute}\"")),
                    "{html}"
                );
                assert!(
                    html.contains(&format!("data-container=\"{container_attribute}\"")),
                    "{html}"
                );
                // Every mode must retain its SSR fallback before browser capability detection.
                assert!(
                    html.contains("data-syntax-token=\"keyword\">const</span>"),
                    "{html}"
                );
                assert!(html.contains(" π "), "{html}");
                assert!(
                    html.contains("data-syntax-token=\"number\">3</span>"),
                    "{html}"
                );
                assert!(!html.contains("data-syntax-ranges="), "{html}");
            }
        }
    }
}

#[test]
fn custom_language_exposes_open_vocabulary_and_receives_original_utf8_source() {
    let mut dom = VirtualDom::new(|| {
        let language = create_code_language(
            "Application grammar".to_owned(),
            vec!["app-syntax".to_owned(), "application-alias".to_owned()],
            Callback::new(|(source, name): (String, String)| {
                assert_eq!(source, "π <unsafe>");
                assert_eq!(name, "Application grammar");
                vec![CodeToken {
                    kind: CodeTokenKind::Keyword,
                    range: 0..2,
                }]
            }),
        );
        assert_eq!(language.name(), "Application grammar");
        assert_eq!(
            language.identifiers().collect::<Vec<_>>(),
            ["app-syntax", "application-alias"]
        );
        rsx! {
            CodeBlockWithOptions {
                block: CodeBlockProps::builder().code("π <unsafe>").has_copy_button(false).build(),
                options: CodeBlockOptions { language_value: Some(language), ..Default::default() },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-language=\"app-syntax\""), "{html}");
    assert!(html.contains(">Application grammar</span>"), "{html}");
    assert!(
        html.contains("data-syntax-token=\"keyword\">π</span>"),
        "{html}"
    );
    assert!(html.contains(" &#60;unsafe&#62;"), "{html}");
    assert!(!html.contains("<unsafe>"), "{html}");
}
