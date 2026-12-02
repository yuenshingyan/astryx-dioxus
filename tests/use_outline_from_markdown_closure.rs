use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{CitationSource, Markdown};

#[test]
fn heading_marker_is_a_citation_only_with_a_matching_source() {
    let source = "# Intro [ref]";
    let sources = HashMap::from([(
        "ref".to_owned(),
        CitationSource {
            title: Some("Reference".into()),
            url: Some("/reference".into()),
            ..CitationSource::default()
        },
    )]);
    let with_sources = render_element(rsx! { Markdown { source, sources } });
    let without_sources = render_element(rsx! { Markdown { source } });

    let cited = heading_contents(&with_sources);
    assert!(cited.contains("Intro"), "{cited}");
    assert!(cited.contains(r#"role="doc-noteref""#), "{cited}");
    assert!(cited.contains(r#"href="/reference""#), "{cited}");
    assert!(!cited.contains("[ref]"), "{cited}");

    let uncited = heading_contents(&without_sources);
    assert!(uncited.contains("Intro [ref]"), "{uncited}");
    assert!(!uncited.contains(r#"role="doc-noteref""#), "{uncited}");
}

fn heading_contents(html: &str) -> &str {
    html.split_once("<h1")
        .and_then(|(_, heading)| heading.split_once('>'))
        .and_then(|(_, contents)| contents.split_once("</h1>"))
        .map(|(contents, _)| contents)
        .unwrap_or_else(|| panic!("missing rendered h1: {html}"))
}
