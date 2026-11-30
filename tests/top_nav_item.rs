use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{LinkProvider, LinkRenderProps, TopNavItem};

#[test]
fn router_receives_only_enabled_destinations() {
    let mut dom = VirtualDom::new(|| {
        let router = |props: LinkRenderProps| rsx! { a { href: props.href, target: props.target, "data-router": "yes", ..props.attributes, {props.children} } };
        rsx! {
            LinkProvider { component: router,
                TopNavItem { label: "Current", href: "/current", target: "_self", is_selected: true }
                TopNavItem { label: "Disabled", href: "/disabled", target: "_blank", is_disabled: true }
                TopNavItem { label: "Rejected", href: "javascript:void(0)" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-router=\"yes\"").count(), 1, "{html}");
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 2, "{html}");
    assert!(
        html.contains("aria-current=\"page\"")
            && html.contains("href=\"/current\"")
            && html.contains("target=\"_self\""),
        "{html}"
    );
    assert!(
        !html.contains("/disabled") && !html.contains("_blank") && !html.contains("javascript:"),
        "{html}"
    );
}

#[test]
fn explicit_link_renderer_takes_precedence_over_provider() {
    let mut dom = VirtualDom::new(|| {
        let provider =
            |props: LinkRenderProps| rsx! { a { "data-provider": "yes", {props.children} } };
        let explicit = |props: LinkRenderProps| rsx! { a { "data-explicit": "yes", href: props.href, ..props.attributes, {props.children} } };
        rsx! {
            LinkProvider { component: provider,
                TopNavItem { label: "Settings", href: "/settings", render_link: explicit }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("data-explicit=\"yes\"") && html.contains("href=\"/settings\""),
        "{html}"
    );
    assert!(!html.contains("data-provider"), "{html}");
}

#[test]
fn content_modes_render_visible_text_or_an_icon_only_name() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNavItem { label: "Regular item", href: "/regular", icon: rsx! { span { "Icon glyph" } } }
            TopNavItem { label: "Original label", href: "/custom", strong { "Replacement content" } }
            TopNavItem { label: "Icon-only name", href: "/icon", is_icon_only: true, icon: rsx! { span { "Icon glyph" } },
                "Hidden child"
            }
            TopNavItem { label: "Fallback label", href: "/fallback", is_icon_only: true }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for text in ["Regular item", "Replacement content", "Fallback label"] {
        assert!(html.contains(text), "{html}");
    }
    for text in [
        "Original label",
        "Hidden child",
        "aria-current",
        "aria-disabled",
    ] {
        assert!(!html.contains(text), "{html}");
    }
    assert_eq!(html.matches("Icon glyph").count(), 2, "{html}");
    assert_eq!(html.matches("data-icon-only=\"true\"").count(), 1, "{html}");
    assert_eq!(html.matches("aria-label=").count(), 1, "{html}");
    assert!(
        html.contains("aria-label=\"Icon-only name\"") && !html.contains(">Icon-only name<"),
        "{html}"
    );
}
