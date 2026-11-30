use astryx_dioxus::{
    Button, Link, LinkComponentType, LinkProvider, LinkRenderProps, use_link_component,
};
use dioxus::prelude::*;

fn render_link(props: LinkRenderProps, marker: &'static str) -> Element {
    rsx! {
        a {
            href: props.href, target: props.target, rel: props.rel,
            onclick: props.onclick, onkeydown: props.onkeydown, onmounted: props.onmounted,
            "data-adapter": marker,
            ..props.attributes,
            {props.children}
        }
    }
}

fn outer(props: LinkRenderProps) -> Element {
    render_link(props, "outer")
}
fn inner(props: LinkRenderProps) -> Element {
    render_link(props, "inner")
}

#[component]
fn RendererProbe(#[props(default)] component: Option<LinkComponentType>) -> Element {
    let renderer = use_link_component(component);
    rsx! { output { "data-has-renderer": renderer.is_some().to_string() } }
}

#[test]
fn shared_link_provider_supports_native_fallback_nearest_provider_and_explicit_override() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RendererProbe {}
            LinkProvider { component: outer,
                Button { label: "Outer", href: "/outer" }
                LinkProvider { component: inner,
                    Button { label: "Inner", href: "/inner" }
                    Button { label: "Override", href: "/override", render_link: outer }
                    Button { label: "Disabled", href: "/disabled", is_disabled: true }
                    RendererProbe {}
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert_eq!(html.matches("data-adapter=\"outer\"").count(), 2, "{html}");
    assert_eq!(html.matches("data-adapter=\"inner\"").count(), 1, "{html}");
    assert!(!html.contains("href=\"/disabled\""), "{html}");
    assert!(html.contains("data-has-renderer=\"false\""), "{html}");
    assert!(html.contains("data-has-renderer=\"true\""), "{html}");
}

#[test]
fn link_uses_the_nearest_provider_unless_overridden_or_disabled() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            LinkProvider { component: outer,
                LinkProvider { component: inner,
                    Link { id: "nested", href: "/nested", "Nested" }
                    Link { id: "override", href: "/override", render_link: outer, "Override" }
                    Link { id: "disabled", href: "/disabled", is_disabled: true, "Disabled" }
                }
                Link { id: "sibling", href: "/sibling", "Sibling" }
            }
            Link { id: "native", href: "/native", "Native" }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for (id, adapter, has_href) in [
        ("nested", Some("inner"), true),
        ("override", Some("outer"), true),
        ("disabled", None, false),
        ("sibling", Some("outer"), true),
        ("native", None, true),
    ] {
        let root = html
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
            .find(|tag| tag.starts_with("a ") && tag.contains(&format!(" id=\"{id}\"")))
            .unwrap_or_else(|| panic!("missing anchor {id}: {html}"));
        assert_eq!(root.contains(" href="), has_href, "{root}");
        if let Some(adapter) = adapter {
            assert!(
                root.contains(&format!(" data-adapter=\"{adapter}\"")),
                "{root}"
            );
        } else {
            assert!(!root.contains(" data-adapter="), "{root}");
        }
    }
}
