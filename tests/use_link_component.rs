use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;

use astryx_dioxus::{Link, LinkComponent, LinkProvider, LinkRenderProps, use_safe_link_component};

fn router(mut props: LinkRenderProps, name: &'static str) -> Element {
    let destination = props.take_to();
    rsx! {
        a { href: destination, "data-router": name, "data-original-href": props.href,
            ..props.attributes, {props.children}
        }
    }
}

fn outer(props: LinkRenderProps) -> Element {
    router(props, "outer")
}

fn inner(props: LinkRenderProps) -> Element {
    router(props, "inner")
}

fn unexpected_router(_: LinkRenderProps) -> Element {
    panic!("a native override or rejected destination must not call the router")
}

#[component]
fn SharedLink(
    id: &'static str,
    href: &'static str,
    #[props(default)] to: Option<&'static str>,
    #[props(default)] component: Option<LinkComponent>,
) -> Element {
    let renderer = use_safe_link_component(component);
    let initial_renderer = use_hook(|| renderer);
    let props = LinkRenderProps {
        href: Some(href.into()),
        target: Some("_blank".into()),
        rel: Some("noopener".into()),
        attributes: vec![
            Attribute::new("id", id, None, false),
            Attribute::new(
                "data-same-renderer",
                (renderer == initial_renderer).to_string(),
                None,
                false,
            ),
            Attribute::new("aria-label", "Read notes", None, false),
            Attribute::new("download", "notes.txt", None, false),
        ],
        onclick: EventHandler::default(),
        onkeydown: EventHandler::default(),
        onmounted: EventHandler::default(),
        children: rsx! { "Notes" },
    };
    renderer.render(if let Some(to) = to {
        props.with_to(to)
    } else {
        props
    })
}

fn anchor<'a>(html: &'a str, id: &str) -> &'a str {
    html.split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.starts_with("a ") && tag.contains(&format!(" id=\"{id}\"")))
        .unwrap_or_else(|| panic!("missing anchor {id}: {html}"))
}

#[test]
fn shared_links_select_the_nearest_provider_or_an_explicit_override() {
    let mut dom = VirtualDom::new(|| {
        let explicit = use_hook(|| LinkComponent::Custom(Callback::new(outer)));
        rsx! {
            SharedLink { id: "fallback", href: "/fallback", to: "/ignored" }
            LinkProvider { component: outer,
                SharedLink { id: "outer", href: "/outer" }
                LinkProvider { component: inner,
                    SharedLink { id: "nearest", href: "/href", to: "/route?view=all#top" }
                    SharedLink { id: "override", href: "/override", component: explicit }
                    SharedLink { id: "empty", href: "/not-used", to: "" }
                    Link { id: "styled", href: "/fallback", "to": "/styled-route", "Styled" }
                }
            }
            LinkProvider { component: unexpected_router,
                SharedLink { id: "download", href: "data:text/plain,notes", component: LinkComponent::Native }
                SharedLink { id: "out-of-app", href: "https://example.com/notes", to: "/in-app", component: LinkComponent::Native }
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for (id, href, router) in [
        ("fallback", "/fallback", None),
        ("outer", "/outer", Some("outer")),
        ("nearest", "/route?view=all#top", Some("inner")),
        ("override", "/override", Some("outer")),
        ("empty", "", Some("inner")),
        ("styled", "/styled-route", Some("inner")),
        ("download", "data:text/plain,notes", None),
        ("out-of-app", "https://example.com/notes", None),
    ] {
        let root = anchor(&html, id);
        assert!(root.contains(&format!(" href=\"{href}\"")), "{root}");
        assert!(!root.contains(" to="), "{root}");
        if let Some(router) = router {
            assert!(
                root.contains(&format!(" data-router=\"{router}\"")),
                "{root}"
            );
        } else {
            assert!(!root.contains(" data-router="), "{root}");
        }
    }
    assert!(anchor(&html, "nearest").contains("data-original-href=\"/href\""));
    let download = anchor(&html, "download");
    assert!(download.contains(" download=\"notes.txt\""), "{download}");
    assert!(download.contains(" target=\"_blank\""), "{download}");
    assert!(download.contains(" rel=\"noopener\""), "{download}");
}

#[test]
fn resolved_identity_stays_stable_when_destinations_change() {
    let mut dom = VirtualDom::new(|| {
        let href = use_context_provider(|| Signal::new("/first"));
        let renderer = use_hook(|| Callback::new(outer));
        let explicit = use_hook(|| LinkComponent::Custom(Callback::new(inner)));
        let href = href();
        rsx! {
            SharedLink { id: "native", href }
            LinkProvider { component: renderer,
                SharedLink { id: "inherited", href }
                SharedLink { id: "explicit", href, component: explicit }
            }
        }
    });
    dom.rebuild_to_vec();
    let html = dioxus_ssr::render(&dom);
    for id in ["native", "inherited", "explicit"] {
        assert!(anchor(&html, id).contains(" href=\"/first\""), "{html}");
    }

    dom.in_runtime(|| {
        let mut href =
            consume_context_from_scope::<Signal<&'static str>>(ScopeId::APP).expect("test href");
        href.set("/second");
    });
    dom.render_immediate_to_vec();

    let html = dioxus_ssr::render(&dom);
    for id in ["native", "inherited", "explicit"] {
        let root = anchor(&html, id);
        assert!(root.contains(" href=\"/second\""), "{root}");
        assert!(root.contains(" data-same-renderer=\"true\""), "{root}");
    }
}

#[test]
fn rejected_destinations_never_reach_the_router_or_the_anchor() {
    let mut dom = VirtualDom::new(|| {
        let explicit = use_hook(|| LinkComponent::Custom(Callback::new(unexpected_router)));
        rsx! {
            SharedLink { id: "no-provider", href: "/safe", to: "data: text/html,invalid" }
            SharedLink { id: "custom-override", href: "vbscript:invalid", to: "/safe", component: explicit }
            LinkProvider { component: unexpected_router,
                SharedLink { id: "provider-href", href: "java\nscript:invalid", to: "/safe" }
                SharedLink { id: "provider-to", href: "/safe", to: "\tJaVaScRiPt:invalid" }
                SharedLink { id: "native-override", href: "/safe", to: "vbscript:invalid", component: LinkComponent::Native }
                Link { id: "styled", href: "/safe", "to": "data: text/html,invalid", "Styled" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for id in [
        "no-provider",
        "custom-override",
        "provider-href",
        "provider-to",
        "native-override",
        "styled",
    ] {
        let root = anchor(&html, id);
        assert!(!root.contains(" href="), "{root}");
        assert!(!root.contains(" to="), "{root}");
        assert!(!root.contains(" data-router="), "{root}");
        if id != "styled" {
            assert!(root.contains(" aria-label=\"Read notes\""), "{root}");
        }
    }
}
