use astryx_dioxus::{
    LinkProvider, LinkRenderProps, LinkifyMatch, LinkifyPattern, UseLinkifyOptions, use_linkify,
};
use dioxus::prelude::*;

fn marked_router(props: LinkRenderProps) -> Element {
    rsx! {
        a {
            href: props.href, target: props.target, rel: props.rel,
            onclick: props.onclick, onkeydown: props.onkeydown, onmounted: props.onmounted,
            "data-linkify-provider": "nearest",
            ..props.attributes,
            {props.children}
        }
    }
}

fn unexpected_outer_router(_: LinkRenderProps) -> Element {
    panic!("linkified links must use the nearest provider")
}

#[component]
fn PlainTextContainer() -> Element {
    let options = use_hook(|| UseLinkifyOptions {
        patterns: vec![LinkifyPattern::new(
            |text| {
                text.match_indices("#123")
                    .map(|(start, matched)| LinkifyMatch {
                        range: start..start + matched.len(),
                        captures: vec![],
                    })
                    .collect()
            },
            |_| "/issues/123".into(),
        )],
        ..Default::default()
    });
    let nodes = use_linkify(
        "<b>Feed</b> http://a.test and https://b.test; hi@example.com #123 end",
        options,
    )?;
    rsx! { p { {nodes} } }
}

fn assert_inline_links(html: &str, has_provider: bool) {
    assert!(html.starts_with("<p>"), "{html}");
    assert!(html.ends_with("</p>"), "{html}");
    assert!(html.contains("&#60;b&#62;Feed&#60;/b&#62;"), "{html}");
    assert!(!html.contains("<b>"), "{html}");
    assert!(!html.contains("<div"), "{html}");
    assert!(html.contains(" end</p>"), "{html}");
    let anchors: Vec<_> = html
        .split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .filter(|tag| tag.starts_with("a "))
        .collect();
    assert_eq!(anchors.len(), 4, "{html}");
    for (anchor, href, is_external) in [
        (anchors[0], "http://a.test", true),
        (anchors[1], "https://b.test;", true),
        (anchors[2], "mailto:hi@example.com", false),
        (anchors[3], "/issues/123", false),
    ] {
        assert!(anchor.contains(&format!("href=\"{href}\"")), "{anchor}");
        assert_eq!(
            anchor.contains("target=\"_blank\""),
            is_external,
            "{anchor}"
        );
        assert_eq!(
            anchor.contains("data-linkify-provider=\"nearest\""),
            has_provider,
            "{anchor}"
        );
        if is_external {
            let rel = anchor
                .split("rel=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let tokens: Vec<_> = rel.split_whitespace().collect();
            assert!(tokens.contains(&"noopener"), "{anchor}");
            assert!(tokens.contains(&"noreferrer"), "{anchor}");
        } else {
            assert!(!anchor.contains("target="), "{anchor}");
        }
    }
}

#[test]
fn plain_text_container_renders_external_urls_mailto_and_custom_links_without_markup_parsing() {
    let mut dom = VirtualDom::new(PlainTextContainer);
    dom.rebuild_in_place();
    assert_inline_links(&dioxus_ssr::render(&dom), false);
}

#[test]
fn every_detected_link_uses_the_nearest_provider_inside_the_text_container() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            LinkProvider { component: unexpected_outer_router,
                LinkProvider { component: marked_router,
                    PlainTextContainer {}
                }
            }
        }
    });
    dom.rebuild_in_place();
    assert_inline_links(&dioxus_ssr::render(&dom), true);
}
