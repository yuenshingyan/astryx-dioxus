use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CodeBlock, CodeBlockProps, CodeBlockWithLanguage};

#[test]
fn copy_mounts_separate_polite_and_assertive_regions_before_feedback() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CodeBlock {
                code: "let value = 1;",
                has_copy_button: true,
                copied_message: "Source copied",
                copy_error_message: "Clipboard unavailable",
            }
            CodeBlock { code: "No copy action", has_copy_button: false }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    for (marker, role) in [
        ("data-code-block-status", "status"),
        ("data-code-block-error", "alert"),
    ] {
        let mut regions = html.split('<').filter(|tag| tag.contains(marker));
        let region = regions.next().expect("copy live region");
        assert!(region.contains(&format!("role=\"{role}\"")), "{region}");
        assert_eq!(region.split_once('>').map(|(_, text)| text), Some(""));
        assert!(
            regions.next().is_none(),
            "copy-disabled block should not add a live region"
        );
    }
    assert!(!html.contains("Source copied") && !html.contains("Clipboard unavailable"));
}

fn language_block(language: &'static str, source: &'static str) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(language, source)| {
            rsx! {
                CodeBlockWithLanguage { language, block: CodeBlockProps::builder().code(source).build() }
            }
        },
        (language, source),
    );
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn built_in_identifiers_and_aliases_render_syntax_on_the_server() {
    for (identifiers, source, kind, text) in [
        (
            "typescript javascript ts js tsx jsx",
            "const x = 3;",
            "keyword",
            "const",
        ),
        ("json", r#"{"key": 3}"#, "property", "&#34;key&#34;"),
        ("html xml svg", "<item value='3'>", "attribute", "value"),
        ("css scss less", "a { color: red; }", "property", "color"),
        ("python py", "def hello():", "keyword", "def"),
        ("bash sh zsh shell", "echo 'hello'", "keyword", "echo"),
        ("php", "echo $word;", "keyword", "echo"),
        ("hack", "async function hello()", "keyword", "async"),
        ("yaml yml", "user: true", "property", "user"),
        ("markdown md", "# Title", "keyword", "# Title"),
        ("c h", "int x = 3;", "keyword", "int"),
        (
            "cpp c++ cc cxx hpp hh",
            "namespace demo {}",
            "keyword",
            "namespace",
        ),
        ("sql", "SELECT 'hello';", "keyword", "SELECT"),
        ("rust rs", "fn hello() {}", "keyword", "fn"),
        ("kotlin kt kts", "fun hello() {}", "keyword", "fun"),
        ("swift", "func hello() {}", "keyword", "func"),
        ("go golang", "func hello() {}", "keyword", "func"),
    ] {
        for language in identifiers.split_ascii_whitespace() {
            let html = language_block(language, source);
            assert!(
                html.contains(&format!("data-syntax-token=\"{kind}\">{text}</span>")),
                "{language}: {html}"
            );
            assert!(
                html.contains(&format!("data-language=\"{language}\"")),
                "{html}"
            );
        }
    }
}

#[test]
fn unknown_and_plaintext_do_not_infer_a_grammar() {
    for language in ["plaintext", "", "java", "unknown"] {
        let html = language_block(language, "const π = <unsafe>;");
        assert!(!html.contains("data-syntax-token"), "{html}");
        assert!(html.contains("const π = &#60;unsafe&#62;;"), "{html}");
        assert_eq!(
            html.contains("astryx-code-block__header"),
            matches!(language, "java" | "unknown")
        );
    }
}

#[test]
fn multiline_tokens_preserve_unicode_and_escape_source_markup() {
    let html = language_block("rust", "/* <one>\nπ */\nlet x = r#\"<two>\"#;\n");
    for (kind, text) in [
        ("comment", "/* &#60;one&#62;"),
        ("comment", "π */"),
        ("keyword", "let"),
        ("string", "r#&#34;&#60;two&#62;&#34;#"),
    ] {
        assert!(
            html.contains(&format!("data-syntax-token=\"{kind}\">{text}</span>")),
            "{html}"
        );
    }
    assert!(!html.contains("<one>") && !html.contains("<two>"));
    assert_eq!(html.matches("class=\"astryx-code-block__line\"").count(), 4);
}

#[test]
fn diff_markers_and_headers_stay_outside_the_grammar() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CodeBlockWithLanguage {
                language: "ts",
                block: CodeBlockProps::builder()
                    .code("--- a/file\n+++ b/file\n@@ -1 +1 @@\n-const π = 1;\n+const π = 2;\n")
                    .is_diff(true).is_collapsible(true).collapsible_threshold(1)
                    .has_line_numbers(true).start_line_number(40).highlight_lines(vec![44])
                    .build(),
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("ts diff</button>"), "{html}");
    assert!(html.contains("aria-label=\"ts diff\""), "{html}");
    assert_eq!(html.matches("data-diff=\"header\"").count(), 3);
    assert_eq!(
        html.matches("data-syntax-token=\"keyword\">const</span>")
            .count(),
        2
    );
    assert_eq!(html.matches("data-syntax-token=\"number\"").count(), 2);
    assert!(html.contains("data-number=\"44\"") && html.contains("data-highlighted=\"true\""));
    assert!(html.contains("__diff-marker\">+</span>") && html.contains("__diff-marker\">-</span>"));
    assert!(html.contains(" π "));
}

#[test]
fn hiding_language_label_keeps_tokens_without_enabling_disclosure() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CodeBlockWithLanguage {
                language: "py", has_language_label: false,
                block: CodeBlockProps::builder().code("# comment\nprint('hello')")
                    .is_collapsible(true).collapsible_threshold(1).has_copy_button(true).build(),
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(!html.contains("astryx-code-block__header") && !html.contains("aria-expanded"));
    assert!(html.contains("data-corner-actions=\"true\""));
    assert!(html.contains("data-syntax-token=\"comment\"># comment</span>"));
    assert!(html.contains("data-syntax-token=\"keyword\">print</span>"));
    assert!(html.contains("data-syntax-token=\"string\""));
}
