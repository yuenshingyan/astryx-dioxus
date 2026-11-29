use astryx_dioxus::{HeadingLevel, Markdown, MarkdownContentAlign, MarkdownDensity, TextDisplay};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn renders_showcase_document_and_nested_formatting() {
    let html = render_element(rsx! {
        Markdown { source: "# Markdown Demo\n\nRenders **markdown** with *design-system-consistent* styling.\n\n## Features\n\n- Headings mapped to the Astryx type scale\n- **Bold**, *italic*, and ~~strikethrough~~ text\n- [Links](https://example.com) with external detection\n\n> Block quote indented text\n\n***both*** and `code`\n\n---" }
    });
    for needle in [
        "role=\"document\"",
        "<h1",
        "Markdown Demo</h1>",
        "<h2",
        "<strong",
        "markdown</strong>",
        "<em>design-system-consistent</em>",
        "<del",
        "strikethrough</del>",
        "<ul",
        "<li",
        "<blockquote",
        "<em><strong",
        "both</strong></em>",
        "<code",
        "<hr",
        "target=\"_blank\"",
        "rel=\"noopener noreferrer\"",
    ] {
        assert!(html.contains(needle), "missing {needle}: {html}");
    }
}

#[test]
fn renders_compact_shifted_headings_fences_and_task_state() {
    let html = render_element(rsx! {
        Markdown {
            density: MarkdownDensity::Compact, heading_level_start: HeadingLevel::Three,
            content_align: MarkdownContentAlign::Center,
            source: "## Design Tokens\n\n###### Last level\n\n```typescript\nconst tokens = '**literal**';\n```\n\n- [x] Parser\n- [ ] Stories\n\n3. Start\n   - Nested\n4. Next",
        }
    });
    for needle in [
        "data-density=\"compact\"",
        "data-content-align=\"center\"",
        "<h4",
        "<h6",
        "**literal**",
        "Copy code",
        "type=\"checkbox\"",
        "data-checked=\"true\"",
        "aria-readonly=\"true\"",
        "<ol",
        "start=3",
        "Nested",
    ] {
        assert!(html.contains(needle), "missing {needle}: {html}");
    }
    assert_eq!(html.matches("type=\"checkbox\"").count(), 2);
}

#[test]
fn inline_rendering_escapes_html_and_refuses_unsafe_destinations() {
    let html = render_element(rsx! {
        Markdown { display: TextDisplay::Inline,
            source: "# literal <script>raw</script> &copy; [bad](jav&#x61;script&colon;run()) [blocked](DaTa:text/plain,source) ![blocked](d&#97;ta:image/png,x) [docs](/guide#start) ![*alt*](/logo.svg)  \nnext",
        }
    });
    assert!(html.starts_with("<span"));
    assert!(!html.contains("role=\"document\""));
    assert!(!html.contains("<h1"));
    assert!(!html.contains("<script>"));
    assert!(html.contains("&#60;script&#62;raw&#60;/script&#62;"));
    assert!(html.contains('©'));
    assert_eq!(html.matches("<a ").count(), 1);
    assert_eq!(html.matches("<img ").count(), 1);
    assert!(html.contains("[bad]("));
    assert!(html.contains("href=\"/guide#start\""));
    assert!(html.contains("src=\"/logo.svg\""));
    assert!(html.contains("alt=\"alt\""));
    assert!(html.contains("<br"));
}

#[test]
fn renders_table_semantics_alignment_and_ragged_rows() {
    let html = render_element(rsx! {
        Markdown { source: "Intro\nLeft | Middle | Right | Default\n:--- | :---: | ---: | ---\n**Prose** | `A \\| B` | [Docs](/guide) | fine | excess\n| short |\nplain row\n# After\n\n`A \\| B`" }
    });
    for needle in [
        "Intro</div>",
        "role=\"group\" aria-label=\"Table\"",
        "<table",
        "<thead",
        "<tbody",
        "data-dividers=\"grid\"",
        "data-text-overflow=\"wrap\"",
        "min-inline-size:6ch",
        "Prose</strong>",
        "A | B</code>",
        "href=\"/guide\"",
        "short</td>",
        "plain row</td>",
        "After</h1>",
        "A \\| B</code>",
    ] {
        assert!(html.contains(needle), "missing {needle}: {html}");
    }
    assert_eq!(html.matches("<th ").count(), 4);
    assert_eq!(html.matches("scope=\"col\"").count(), 4);
    assert_eq!(html.matches("<td ").count(), 12);
    for align in ["start", "center", "end"] {
        assert_eq!(
            html.matches(&format!("data-cell-align=\"{align}\""))
                .count(),
            4
        );
    }
    assert_eq!(html.matches("data-astryx-scroll-viewport=").count(), 1);
    assert!(!html.contains("excess"));
}

#[test]
fn shields_table_syntax_and_uses_the_same_safe_inline_rendering() {
    let source = r#"| A | B |
| --- |

| C | D |
| --- | oops |

```markdown
| fenced |
| --- |
```

> | Nested |
> | --- |
> | &copy; \| [blocked](data:text/plain,x) <i>raw</i> |

| Header only |
| --- |"#;
    let html = render_element(rsx! { Markdown { source } });
    assert_eq!(html.matches("<table ").count(), 2);
    assert_eq!(html.matches("<tbody").count(), 1);
    assert!(html.contains("| A | B |"));
    assert!(html.contains("| C | D |"));
    assert!(html.contains("| fenced |"));
    let quote = html
        .split_once("<blockquote")
        .unwrap()
        .1
        .split_once("</blockquote>")
        .unwrap()
        .0;
    assert!(quote.contains("Nested</th>"));
    assert!(quote.contains("© | [blocked]"));
    assert!(quote.contains("&#60;i&#62;raw&#60;/i&#62;"));
    assert!(!quote.contains("href="));
    assert!(html.contains("Header only</th>"));

    let inline = render_element(
        rsx! { Markdown { source: "| Cell |\n| --- |", display: TextDisplay::Inline } },
    );
    assert!(!inline.contains("<table"));
    assert!(inline.contains("| Cell |"));
}
