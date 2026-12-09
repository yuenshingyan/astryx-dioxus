use astryx_dioxus::{LinkifyMatch, LinkifyNode, LinkifyPattern, UseLinkifyOptions, linkify};

#[test]
fn builtins_toggle_preserves_custom_references_and_interleaved_text() {
    let text = "See #123 http://a.test https://b.test hi@example.com end";
    let issue = LinkifyPattern::new(
        |text| {
            text.match_indices("#123")
                .map(|(start, matched)| LinkifyMatch {
                    range: start..start + matched.len(),
                    captures: vec![Some(start + 1..start + matched.len())],
                })
                .collect()
        },
        |m| {
            assert_eq!(m.get(0), Some("#123"));
            format!("/issues/{}", m.get(1).unwrap())
        },
    );
    let options = UseLinkifyOptions {
        patterns: vec![issue],
        ..Default::default()
    };
    assert!(options.has_builtins);
    let expected = vec![
        LinkifyNode::Text("See ".into()),
        LinkifyNode::Link {
            href: "/issues/123".into(),
            label: "#123".into(),
            is_external: false,
        },
        LinkifyNode::Text(" ".into()),
        LinkifyNode::Link {
            href: "http://a.test".into(),
            label: "http://a.test".into(),
            is_external: true,
        },
        LinkifyNode::Text(" ".into()),
        LinkifyNode::Link {
            href: "https://b.test".into(),
            label: "https://b.test".into(),
            is_external: true,
        },
        LinkifyNode::Text(" ".into()),
        LinkifyNode::Link {
            href: "mailto:hi@example.com".into(),
            label: "hi@example.com".into(),
            is_external: false,
        },
        LinkifyNode::Text(" end".into()),
    ];
    assert_eq!(linkify(text, &options).unwrap(), expected);
    assert_eq!(
        linkify(
            text,
            &UseLinkifyOptions {
                has_builtins: true,
                ..options.clone()
            }
        )
        .unwrap(),
        expected
    );
    let custom_only = UseLinkifyOptions {
        has_builtins: false,
        ..options
    };
    assert_eq!(
        linkify(text, &custom_only).unwrap(),
        vec![
            LinkifyNode::Text("See ".into()),
            LinkifyNode::Link {
                href: "/issues/123".into(),
                label: "#123".into(),
                is_external: false,
            },
            LinkifyNode::Text(" http://a.test https://b.test hi@example.com end".into()),
        ]
    );
    assert_eq!(
        linkify("", &custom_only).unwrap(),
        vec![LinkifyNode::Text(String::new())]
    );
}

#[test]
fn earlier_url_beats_a_ticket_inside_it_without_parsing_markup() {
    let text = "<b>http://example.test/T123</b> T456";
    let tickets = LinkifyPattern::new(
        |text| {
            text.match_indices('T')
                .map(|(start, _)| LinkifyMatch {
                    range: start..start + 4,
                    captures: vec![Some(start + 1..start + 4), None],
                })
                .collect()
        },
        |m| format!("/tickets/{}", m.get(1).unwrap()),
    )
    .with_label(|m| {
        assert_eq!(m.get(2), None);
        format!("Ticket {}", m.get(1).unwrap())
    });
    let options = UseLinkifyOptions {
        patterns: vec![tickets],
        ..Default::default()
    };
    assert_eq!(
        linkify(text, &options).unwrap(),
        vec![
            LinkifyNode::Text("<b>".into()),
            LinkifyNode::Link {
                href: "http://example.test/T123".into(),
                label: "http://example.test/T123".into(),
                is_external: true,
            },
            LinkifyNode::Text("</b> ".into()),
            LinkifyNode::Link {
                href: "/tickets/456".into(),
                label: "Ticket 456".into(),
                is_external: false,
            },
        ]
    );
}
