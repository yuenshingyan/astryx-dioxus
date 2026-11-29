use dioxus::prelude::*;

use astryx_dioxus::{CodeBlock, CodeBlockProps, CodeBlockWithLanguage};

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
    rsx! {
        section { id: "code-block-examples",
            h2 { "Code Block" }
            CodeBlockWithLanguage {
                language: "typescript",
                block: CodeBlockProps::builder().code(SOURCE).title("useUser.ts".to_owned())
                    .has_line_numbers(true).has_copy_button(true).build(),
            }
            div { id: "code-block-disclosure-example",
                h3 { "Collapsible source" }
                CodeBlock { code: SOURCE, title: "Source excerpt", is_collapsible: true, has_copy_button: true,
                    highlight_lines: vec![8, 9, 10],
                    end_content: rsx! { button { r#type: "button", onclick: move |_| is_saved.toggle(), if is_saved() { "Saved" } else { "Save excerpt" } } },
                }
            }
            div { id: "code-block-corner-example",
                h3 { "Headerless source" }
                CodeBlock { code: "let answer = 42;", has_copy_button: true,
                    end_content: rsx! { a { href: "#code-block-disclosure-example", "See full excerpt" } },
                }
            }
            div { id: "code-block-width-example", style: "inline-size:360px;max-inline-size:100%",
                h3 { "Preferred width" }
                CodeBlock { code: "let answer = 42;", width: Some(240.into()) }
                CodeBlock { code: "let answer = 42;", width: Some("100%".into()) }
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
            CodeBlockWithLanguage {
                language: "json",
                block: CodeBlockProps::builder().code(JSON_CONFIG).title("package.json".to_owned())
                    .has_line_numbers(true).has_copy_button(true).build(),
            }
        }
    }
}
