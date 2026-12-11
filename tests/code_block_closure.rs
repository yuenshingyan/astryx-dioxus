use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CodeBlockContainer, CodeBlockHighlightMode, CodeBlockOptions, CodeBlockProps, CodeBlockSize,
    CodeBlockWithOptions, CodeToken, CodeTokenKind, create_code_language,
};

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
