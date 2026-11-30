use astryx_dioxus::{LinkifyMatch, LinkifyNode, LinkifyPattern, UseLinkifyOptions, linkify};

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
