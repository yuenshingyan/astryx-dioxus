use astryx_dioxus::{Link, LinkProvider, LinkRenderProps};
use dioxus::prelude::*;

fn unexpected_router(_: LinkRenderProps) -> Element {
    panic!("disabled or rejected links must not invoke the provider")
}

#[test]
fn provider_is_wrapperless_and_leaves_raw_anchors_untouched() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            LinkProvider { component: unexpected_router,
                span { "First child" }
                a { href: "/raw", "Raw anchor" }
                span { "Last child" }
            }
        }
    });
    dom.rebuild_in_place();
    assert_eq!(
        dioxus_ssr::render(&dom),
        "<span>First child</span><a href=\"/raw\">Raw anchor</a><span>Last child</span>"
    );
}

#[test]
fn styled_links_reject_either_destination_without_router_or_fallback() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            LinkProvider { component: unexpected_router,
                Link { id: "bad-href", href: "java\nscript:invalid", "to": "/safe", "Bad href" }
                Link { id: "bad-to", href: "/safe", "to": "data: text/html,invalid", "Bad to" }
                Link { id: "disabled", href: "/safe", "to": "/route", is_disabled: true,
                    render_link: unexpected_router, "Disabled"
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for id in ["bad-href", "bad-to", "disabled"] {
        let root = html
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
            .find(|tag| tag.starts_with("a ") && tag.contains(&format!(" id=\"{id}\"")))
            .unwrap_or_else(|| panic!("missing anchor {id}: {html}"));
        assert!(!root.contains(" href="), "{root}");
        assert!(!root.contains(" to="), "{root}");
        assert!(!root.contains(" target="), "{root}");
        assert!(root.contains(" aria-disabled=\"true\""), "{root}");
        assert!(root.contains(" role=\"link\""), "{root}");
        let tab_indices: Vec<_> = root
            .split_ascii_whitespace()
            .filter_map(|attribute| attribute.strip_prefix("tabindex="))
            .map(|value| value.trim_matches('"'))
            .collect();
        assert_eq!(tab_indices, ["0"], "{root}");
    }
    for label in ["Bad href", "Bad to", "Disabled"] {
        assert!(html.contains(label), "{html}");
    }
}
