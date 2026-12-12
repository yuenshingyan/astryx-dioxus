use dioxus::prelude::*;

use astryx_dioxus::{
    CodeBlock, CodeBlockContainer, CodeBlockHighlightMode, CodeBlockOptions, CodeBlockProps,
    CodeBlockSize, CodeBlockWithLanguage, CodeBlockWithOptions, SizeValue, SyntaxColor,
    SyntaxTheme, SyntaxThemeDefinition, SyntaxThemePreset, SyntaxTokenValue,
};

const SOURCE: &str = r#"import {useState, useEffect} from 'react';

export function useUser(id: string) {
  const [user, setUser] = useState<User | null>(null);

  useEffect(() => {
    fetch(`/api/users/${id}`)
      .then(res => res.json())
      .then(setUser);
  }, [id]);

  return user;
}"#;

const HIGHLIGHTED_SOURCE: &str = r#"interface User {
  id: string;
  name: string;
}

export function useUser(id: string) {
  const [user, setUser] = useState<User>();
  useEffect(() => {
    fetchUser(id).then(setUser);
  }, [id]);
  return user;
}"#;

const BASH_COMMANDS: [&str; 3] = [
    "npm install @astryxdesign/core",
    "yarn add @astryxdesign/theme-neutral",
    "astryx upgrade --from 0.6.0 --apply --path apps/web/src --install-deps\nnpm run build",
];

const TERMINAL: &str = "$ astryx init --features agents\n[ok] AI agent docs: AGENTS.md created (Astryx 0.7.17)\n$ pnpm astryx component CodeBlock --dense";

fn github_dark() -> Option<SyntaxThemeDefinition> {
    // The pinned GitHub Dark palette for the Terminal catalog pattern.
    Some(SyntaxThemeDefinition {
        name: "github-dark".to_owned(),
        colors: [
            "#ff7b72", "#a5d6ff", "#8b949e", "#79c0ff", "#d2a8ff", "#ffa657", "#e6edf3", "#ff7b72",
            "#79c0ff", "#7ee787", "#79c0ff", "#79c0ff", "#c9d1d9", "#0d1117",
        ]
        .map(|value| SyntaxColor::new(value).map(SyntaxTokenValue::Color))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .ok()?
        .try_into()
        .ok()?,
        diff_colors: [None, None, None, None, None],
    })
}

const JSON_CONFIG: &str = r#"{
  "name": "@astryxdesign/core",
  "version": "0.0.5",
  "dependencies": {
    "@astryxdesign/theme-neutral": "^0.1.0",
    "react": "^19.0.0"
  },
  "scripts": {
    "build": "tsup",
    "test": "vitest"
  }
}"#;

#[component]
pub(super) fn CodeBlockExamples() -> Element {
    let mut is_saved = use_signal(|| false);
    let mut has_excerpt_title = use_signal(|| true);
    let mut copies = use_signal(|| 0);
    let mut copy_errors = use_signal(|| 0);
    let scrollable_source = (1..=50)
        .map(|n| format!("const line{n} = {n};"))
        .collect::<Vec<_>>()
        .join("\n");
    let terminal_theme = github_dark();
    rsx! {
        section { id: "code-block-examples",
            h2 { "Code Block" }
            h3 { "CodeBlock" }
            CodeBlockWithLanguage {
                language: "typescript",
                block: CodeBlockProps::builder().code(SOURCE).title("useUser.ts".to_owned())
                    .has_line_numbers(true).has_copy_button(true).build(),
            }
            div { id: "code-block-disclosure-example",
                h3 { "Collapsible source" }
                CodeBlockWithOptions {
                    block: CodeBlockProps::builder().code(SOURCE)
                        .title(has_excerpt_title().then(|| "Source excerpt".to_owned()))
                        .is_collapsible(true).highlight_lines(vec![8, 9, 10])
                        .end_content(rsx! { button { r#type: "button", onclick: move |_| is_saved.toggle(), if is_saved() { "Saved" } else { "Save excerpt" } } })
                        .build(),
                    options: CodeBlockOptions {
                        on_copy: Some(Callback::new(move |()| copies += 1)),
                        on_copy_error: Some(Callback::new(move |_| copy_errors += 1)),
                        ..CodeBlockOptions::default()
                    },
                }
                button { r#type: "button", "data-toggle-excerpt-title": "", onclick: move |_| has_excerpt_title.toggle(),
                    if has_excerpt_title() { "Hide excerpt title" } else { "Show excerpt title" }
                }
                p { "data-copy-counts": "", "Copies: {copies}; failures: {copy_errors}" }
            }
            div { id: "code-block-corner-example",
                h3 { "Headerless source" }
                CodeBlock { code: "let answer = 42;", has_copy_button: true,
                    end_content: rsx! { a { href: "#code-block-disclosure-example", "See full excerpt" } },
                }
            }
            div { id: "code-block-closure-sizing", style: "inline-size:600px;max-inline-size:100%",
                h3 { "Intrinsic and CSS expression sizing" }
                CodeBlock { code: "short" }
                CodeBlock { code: "short", width: SizeValue::from("fit-content") }
                CodeBlock { code: "short", width: SizeValue::from("calc(100% - 2rem)") }
            }
            div { id: "code-block-width-example", style: "inline-size:360px;max-inline-size:100%",
                h3 { "Preferred width" }
                CodeBlockWithOptions {
                    language: "ts", has_language_label: false,
                    block: CodeBlockProps::builder().code("let answer = 42;\n").width(SizeValue::from(240)).build(),
                    options: CodeBlockOptions {
                        highlight_mode: CodeBlockHighlightMode::Ranges,
                        ..CodeBlockOptions::default()
                    },
                }
                CodeBlockWithOptions {
                    language: "ts", has_language_label: false,
                    block: CodeBlockProps::builder().code("let answer = 42;").width(SizeValue::from("100%")).build(),
                    options: CodeBlockOptions {
                        size: CodeBlockSize::Small,
                        container: CodeBlockContainer::Section,
                        highlight_mode: CodeBlockHighlightMode::Spans,
                        ..CodeBlockOptions::default()
                    },
                }
            }
            div { id: "code-block-diff-example",
                h3 { "Unified diff" }
                CodeBlockWithLanguage {
                    language: "rust",
                    block: CodeBlockProps::builder()
                        .code("--- a/settings.rs\n+++ b/settings.rs\n@@ -1,2 +1,2 @@\n-const RETRIES: u8 = 2;\n+const RETRIES: u8 = 3;\n const DELAY: u8 = 5;")
                        .is_diff(true).has_line_numbers(true).has_copy_button(true).build(),
                }
            }
            div { id: "code-block-closure-coordinates",
                h3 { "File-coordinate emphasis and per-block palette" }
                SyntaxTheme { theme: SyntaxThemePreset::GitHubLight.definition(),
                    div { "data-closure-ordinary": "",
                        CodeBlockWithOptions {
                            language: "ts",
                            block: CodeBlockProps::builder()
                                .code("const a = 0;\nconst b = 1;\nconst c = 2;\nconst d = 3;\nconst e = 4;\nconst f = 5;\n")
                                .title("excerpt.ts".to_owned()).has_line_numbers(true)
                                .start_line_number(40).highlight_lines(vec![0, 39, 40, 43, 44, 46]).build(),
                            options: CodeBlockOptions { highlight_mode: CodeBlockHighlightMode::Spans, ..Default::default() },
                        }
                    }
                    div { "data-closure-diff": "",
                        CodeBlockWithOptions {
                            language: "ts",
                            block: CodeBlockProps::builder()
                                .code("--- a/file.ts\n+++ b/file.ts\n@@ -1,2 +1,2 @@\n-const x = 1;\n+const x = 2;\n const y = 3;\n")
                                .is_diff(true).has_line_numbers(true).start_line_number(40)
                                .highlight_lines(vec![0, 39, 40, 43, 44, 46]).build(),
                            options: CodeBlockOptions { syntax_theme: Some(SyntaxThemePreset::Dracula.definition()), ..Default::default() },
                        }
                    }
                    div { "data-closure-sibling": "",
                        CodeBlockWithOptions {
                            language: "ts",
                            block: CodeBlockProps::builder().code("const sibling = 1;").build(),
                            options: CodeBlockOptions { highlight_mode: CodeBlockHighlightMode::Spans, ..Default::default() },
                        }
                    }
                }
            }
            h3 { "Code — Config" }
            CodeBlockWithLanguage {
                language: "json",
                block: CodeBlockProps::builder().code(JSON_CONFIG).title("package.json".to_owned())
                    .has_line_numbers(true).has_copy_button(true).build(),
            }
            h3 { "Code — Snippet" }
            div { id: "code-block-snippet-example", style: "display:grid;gap:var(--spacing-4);inline-size:100%;max-inline-size:400px;",
                for command in BASH_COMMANDS {
                    CodeBlockWithLanguage {
                        language: "bash", has_language_label: false,
                        block: CodeBlockProps::builder().code(command).width(SizeValue::from("100%")).build(),
                    }
                }
            }
            h3 { "Code — Highlighted" }
            CodeBlockWithLanguage {
                language: "typescript",
                block: CodeBlockProps::builder().code(HIGHLIGHTED_SOURCE).title("useUser.ts".to_owned())
                    .has_line_numbers(true).highlight_lines(vec![8, 9, 10]).build(),
            }
            div { id: "code-block-scrollable-example",
                h3 { "Code — Scrollable" }
                CodeBlockWithLanguage {
                    language: "typescript",
                    block: CodeBlockProps::builder().code(scrollable_source).title("many-lines.ts".to_owned())
                        .has_line_numbers(true).max_height(SizeValue::from(280)).build(),
                }
            }
            h3 { "Code — Terminal" }
            if let Some(theme) = terminal_theme {
                div { id: "code-block-terminal-example", style: "inline-size:100%;max-inline-size:480px;",
                    SyntaxTheme { theme,
                        CodeBlockWithLanguage {
                            language: "bash",
                            block: CodeBlockProps::builder().code(TERMINAL).width(SizeValue::from("100%")).build(),
                        }
                    }
                }
            }
        }
    }
}
