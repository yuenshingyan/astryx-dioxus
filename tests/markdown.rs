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
