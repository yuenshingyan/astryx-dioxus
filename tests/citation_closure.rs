use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[path = "../examples/showcase/citation.rs"]
mod citation_showcase;

use citation_showcase::CitationExamples;

fn showcase_html() -> String {
    render_element(rsx! { CitationExamples {} })
}

#[test]
fn showcase_preserves_both_variant_rows_and_optional_links_and_icons() {
    let html = showcase_html();
    let showcase = html
        .split("Citation — Showcase</h3>")
        .nth(1)
        .expect("showcase heading")
        .split("<h3")
        .next()
        .expect("showcase content");
    assert_eq!(showcase.matches("class=\"astryx-citation\"").count(), 6);
    assert_eq!(showcase.matches("data-variant=\"label\"").count(), 3);
    assert_eq!(showcase.matches("data-variant=\"number\"").count(), 3);
    assert_eq!(showcase.matches("role=\"doc-noteref\"").count(), 4);
    assert_eq!(showcase.matches("role=\"group\"").count(), 2);
    assert_eq!(showcase.matches("data-has-icon=\"true\"").count(), 1);
    for text in [
        "Label variant",
        "Number variant",
        "Citation 1: React Documentation",
        "Citation 2: GitHub",
        "Citation 3: Internal reference",
        "Citation 1: TypeScript Handbook",
        "Citation 2: MDN Web Docs",
        "Citation 3: W3C Specification",
    ] {
        assert!(showcase.contains(text), "missing {text}: {showcase}");
    }
}

#[test]
fn source_footer_preserves_ordered_attribution_and_decorative_icons() {
    let html = showcase_html();
    let footer = html
        .split("<footer>")
        .nth(1)
        .expect("source footer")
        .split("</footer>")
        .next()
        .expect("footer content");
    assert!(footer.contains(">Sources</span>"), "{footer}");
    assert_eq!(footer.matches("data-variant=\"label\"").count(), 4);
    assert_eq!(footer.matches("role=\"doc-noteref\"").count(), 4);
    assert_eq!(footer.matches("data-has-icon=\"true\"").count(), 3);
    assert_eq!(footer.matches("aria-hidden=\"true\"").count(), 3);
    assert_eq!(footer.matches("target=\"_blank\"").count(), 4);
    assert_eq!(footer.matches("rel=\"noopener noreferrer\"").count(), 4);
    let mut remaining = footer;
    for (number, title, href) in [
        (1, "React Documentation", "https://react.dev"),
        (
            2,
            "TypeScript Handbook",
            "https://www.typescriptlang.org/docs/handbook/",
        ),
        (3, "MDN Web Docs", "https://developer.mozilla.org"),
        (
            4,
            "W3C WAI-ARIA Specification",
            "https://www.w3.org/TR/wai-aria/",
        ),
    ] {
        remaining = remaining
            .split_once(&format!("aria-label=\"Citation {number}: {title}\""))
            .expect("ordered source name")
            .1;
        assert!(footer.contains(&format!("href=\"{href}\"")), "{footer}");
    }
    assert!(footer.contains("alt=\"\""), "decorative image: {footer}");
}
