use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::code_block_languages::{
    dockerfile::DOCKERFILE, graphql::GRAPHQL, java::JAVA, lua::LUA, objective_c::OBJECTIVE_C,
    powershell::POWERSHELL, ruby::RUBY, thrift::THRIFT, toml::TOML,
};
use astryx_dioxus::{
    CodeBlock, CodeBlockContainer, CodeBlockHighlightMode, CodeBlockOptions, CodeBlockProps,
    CodeBlockSize, CodeBlockWithLanguage, CodeBlockWithOptions, CodeToken, CodeTokenKind, Markdown,
    SyntaxTheme, SyntaxThemePreset, create_code_language,
};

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

fn language_block(language: &str, source: &'static str) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(language, source)| {
            rsx! {
                CodeBlockWithLanguage { language, block: CodeBlockProps::builder().code(source).build() }
            }
        },
        (language.to_owned(), source),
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
    assert_eq!(html.matches("class=\"astryx-code-block__line\"").count(), 3);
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
fn markdown_diff_fences_use_the_same_diff_and_syntax_paths() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Markdown { source: "```diff\n+const x = 1;\n```\n\n```diff-ts\n-const x = 0;\n+const x = 1;\n```" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains(">diff</span>") && html.contains(">ts diff</span>"),
        "{html}"
    );
    assert_eq!(html.matches("data-diff=\"added\"").count(), 2);
    assert_eq!(html.matches("data-diff=\"removed\"").count(), 1);
    assert_eq!(
        html.matches("data-syntax-token=\"keyword\">const</span>")
            .count(),
        2
    );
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

#[test]
fn imported_values_paint_without_registering_built_in_identifiers() {
    for (value, source, kind, text) in [
        (GRAPHQL, "query { viewer }", "keyword", "query"),
        (JAVA, "public class Example {}", "keyword", "public"),
        (THRIFT, "service Demo {}", "keyword", "service"),
        (OBJECTIVE_C, "@interface Demo", "keyword", "@interface"),
        (TOML, "name = 'example'", "property", "name"),
        (POWERSHELL, "Get-Item", "function", "Get-Item"),
        (RUBY, "def demo", "keyword", "def"),
        (LUA, "local demo", "keyword", "local"),
        (DOCKERFILE, "FROM scratch", "keyword", "FROM"),
    ] {
        let name = value.name().to_owned();
        assert!(
            !language_block(value.identifiers().next().unwrap(), source)
                .contains("data-syntax-token")
        );
        let mut dom = VirtualDom::new_with_props(
            |(value, source)| {
                rsx! {
                    CodeBlockWithOptions {
                        block: CodeBlockProps::builder().code(source).build(),
                        options: CodeBlockOptions { language_value: Some(value), ..Default::default() },
                    }
                }
            },
            (value, source),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            html.contains(&format!("data-language=\"{name}\"")),
            "{html}"
        );
        assert!(
            html.contains(&format!("data-syntax-token=\"{kind}\">{text}</span>")),
            "{html}"
        );
    }
}

#[test]
fn custom_language_name_and_identifier_survive_the_legacy_tokenizer_override() {
    let mut dom = VirtualDom::new(|| {
        let tokenizer = Callback::new(|(source, language): (String, String)| {
            assert_eq!(source, "π = 2");
            assert_eq!(language, "My language");
            vec![CodeToken {
                kind: CodeTokenKind::Number,
                range: 5..6,
            }]
        });
        let language = create_code_language(
            "My language".to_owned(),
            vec!["my-lang".to_owned(), "ml".to_owned()],
            Callback::new(|_| {
                vec![CodeToken {
                    kind: CodeTokenKind::Keyword,
                    range: 0..2,
                }]
            }),
        );
        rsx! {
            CodeBlockWithOptions {
                block: CodeBlockProps::builder().code("π = 2").build(),
                options: CodeBlockOptions { language_value: Some(language.clone()), ..Default::default() },
            }
            CodeBlockWithOptions {
                block: CodeBlockProps::builder().code("π = 2").build(),
                options: CodeBlockOptions { language_value: Some(language), tokenizer: Some(tokenizer), ..Default::default() },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches(">My language</span>").count(), 2, "{html}");
    assert!(html.contains("data-language=\"my-lang\""), "{html}");
    assert_eq!(
        html.matches("data-syntax-token=\"keyword\">π</span>")
            .count(),
        1,
        "{html}"
    );
    assert_eq!(
        html.matches("data-syntax-token=\"number\">2</span>")
            .count(),
        1,
        "{html}"
    );
}

#[test]
fn defaults_and_explicit_presentation_render_with_spans_on_the_server() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CodeBlock { code: "plain" }
            CodeBlockWithOptions {
                language: "ts",
                block: CodeBlockProps::builder().code("const x = 3;").has_copy_button(false).is_wrapped(true).build(),
                options: CodeBlockOptions {
                    size: CodeBlockSize::Small,
                    container: CodeBlockContainer::Section,
                    highlight_mode: CodeBlockHighlightMode::Ranges,
                    ..Default::default()
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (attribute, value) in [
        ("size", "md"),
        ("size", "sm"),
        ("container", "card"),
        ("container", "section"),
        ("wrapped", "false"),
        ("wrapped", "true"),
    ] {
        assert!(
            html.contains(&format!("data-{attribute}=\"{value}\"")),
            "{html}"
        );
    }
    assert!(
        !html.contains("data-number=")
            && !html.contains("aria-expanded=")
            && !html.contains("data-diff=")
    );
    assert!(
        html.contains("data-syntax-token=\"keyword\">const</span>")
            && !html.contains("data-syntax-ranges=")
    );
    assert_eq!(html.matches("aria-label=\"Copy code\"").count(), 1);
}

#[test]
fn per_instance_theme_is_scoped_inside_the_inherited_theme() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SyntaxTheme { theme: SyntaxThemePreset::GitHubLight.definition(),
                CodeBlockWithOptions {
                    block: CodeBlockProps::builder().code("overridden palette").build(),
                    options: CodeBlockOptions { syntax_theme: Some(SyntaxThemePreset::Dracula.definition()), ..Default::default() },
                }
                CodeBlock { code: "inherited palette" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let inherited = html
        .find("data-astryx-syntax-theme=\"github-light\"")
        .expect("outer scope");
    let local = html
        .find("data-astryx-syntax-theme=\"dracula\"")
        .expect("local scope");
    let override_source = html.find("overridden palette").expect("overridden code");
    let inherited_source = html.find("inherited palette").expect("sibling code");
    assert!(
        inherited < local && local < override_source && override_source < inherited_source,
        "{html}"
    );
    assert_eq!(html.matches("data-astryx-syntax-theme=").count(), 2);
}

#[test]
fn terminating_newline_does_not_add_a_gutter_row_or_enable_disclosure() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            CodeBlock {
                code: "1\n2\n3\n4\n5\n6\n7\n8\n9\n",
                title: "Nine lines", has_line_numbers: true, start_line_number: 0,
                highlight_lines: vec![0, 9, 10], is_collapsible: true,
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-number=\"1\"") && html.contains("data-number=\"9\""));
    assert_eq!(html.matches("data-number=").count(), 9);
    assert_eq!(html.matches("data-highlighted=\"true\"").count(), 1);
    assert!(!html.contains("aria-expanded="));
}
