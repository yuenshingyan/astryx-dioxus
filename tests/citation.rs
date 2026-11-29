use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Citation, CitationSource, CitationVariant, STYLES};

#[test]
fn link_owns_its_name_role_and_new_tab_attributes() {
    let html = render_element(rsx! {
        Citation { number: 7, variant: CitationVariant::Number, role: "button", "aria-label": "Override",
            source: CitationSource { title: Some("Reference".into()), url: Some("/reference".into()), src: Some("/favicon.png".into()), ..CitationSource::default() },
        }
    });
    for expected in [
        "<a ",
        "role=\"doc-noteref\"",
        "aria-label=\"Citation 7: Reference\"",
        "target=\"_blank\"",
        "rel=\"noopener noreferrer\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("Override") && !html.contains("<img"),
        "{html}"
    );
}

#[test]
fn default_variant_shows_the_title_without_artwork() {
    let html = render_element(rsx! {
        Citation {
            source: CitationSource { title: Some("Reference title".into()), url: Some("../reference#section".into()), ..CitationSource::default() },
            number: 24,
        }
    });
    for expected in [
        r#"data-variant="label""#,
        r#"href="../reference#section""#,
        r#"aria-label="Citation 24: Reference title""#,
        ">Reference title</span>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("data-has-icon") && !html.contains("<img"),
        "{html}"
    );
}

#[test]
fn rejected_and_missing_destinations_keep_the_reference_visible_in_both_variants() {
    for destination in [
        None,
        Some(""),
        Some("JaVa\nScRiPt:example"),
        Some("vbscript:example"),
        Some("data: TEXT/HTML,example"),
    ] {
        for (variant, text) in [
            (CitationVariant::Label, "Source"),
            (CitationVariant::Number, "24"),
        ] {
            let html = render_element(rsx! {
                Citation {
                    source: CitationSource { title: Some("Source".into()), url: destination.map(str::to_owned), ..CitationSource::default() },
                    number: 24,
                    variant,
                }
            });
            assert!(html.starts_with("<span "), "{html}");
            assert!(html.contains(r#"role="group""#), "{html}");
            assert!(
                html.contains(r#"aria-label="Citation 24: Source""#),
                "{html}"
            );
            assert!(html.contains(&format!(">{text}</span>")), "{html}");
            for attribute in ["href=", "target=", "rel=", "tabindex="] {
                assert!(!html.contains(attribute), "unexpected {attribute}: {html}");
            }
        }
    }
}

#[test]
fn node_artwork_takes_precedence_and_only_renders_in_the_label_variant() {
    for variant in [CitationVariant::Label, CitationVariant::Number] {
        let html = render_element(rsx! {
            Citation {
                source: CitationSource {
                    title: Some("Reference".into()),
                    icon: Some(rsx! { svg { "data-testid": "source-mark" } }),
                    src: Some("/favicon.png".into()),
                    ..CitationSource::default()
                },
                number: 24,
                variant,
            }
        });
        let has_artwork = variant == CitationVariant::Label;
        assert_eq!(
            html.contains(r#"data-testid="source-mark""#),
            has_artwork,
            "{html}"
        );
        assert_eq!(
            html.contains(r#"aria-hidden="true""#),
            has_artwork,
            "{html}"
        );
        assert!(!html.contains("<img"), "{html}");
    }
}

#[test]
fn bundled_citation_cursors_are_scoped_to_links() {
    let styles = STYLES.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(styles.contains("a.astryx-citation[href] { cursor: pointer; }"));
    assert!(
        styles.contains(r#"a.astryx-citation[href][aria-disabled="true"] { cursor: default; }"#)
    );
}

#[test]
fn aria_disabled_cursor_state_preserves_native_link_attributes_in_both_variants() {
    for variant in [CitationVariant::Label, CitationVariant::Number] {
        let html = render_element(rsx! {
            Citation {
                number: 7, variant, "aria-disabled": "true",
                source: CitationSource { url: Some("/reference".into()), ..CitationSource::default() },
            }
        });
        assert!(html.starts_with("<a "), "{html}");
        for expected in [
            r#"aria-disabled="true""#,
            r#"href="/reference""#,
            r#"target="_blank""#,
            r#"rel="noopener noreferrer""#,
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
    }
}

#[test]
fn image_resource_is_independent_of_a_rejected_destination() {
    let html = render_element(rsx! {
        Citation { number: 2, source: CitationSource { url: Some("data:text/html,untrusted".into()), src: Some("data:image/png;base64,AA==".into()), ..CitationSource::default() } }
    });
    assert!(
        html.starts_with("<span ") && html.contains("role=\"group\"") && !html.contains("href="),
        "{html}"
    );
    for expected in [
        r#"aria-label="Citation 2: 2""#,
        ">2</span>",
        "<img ",
        r#"src="data:image/png;base64,AA==""#,
        r#"alt="""#,
        r#"aria-hidden="true""#,
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
