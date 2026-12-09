use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{LinkRenderProps, TopNavMegaMenuItem, TopNavRenderMode, TopNavRenderProvider};

fn custom_link(props: LinkRenderProps) -> Element {
    rsx! {
        a {
            "data-custom-link": "true",
            href: props.href,
            onclick: props.onclick,
            ..props.attributes,
            {props.children}
        }
    }
}

#[test]
fn optional_content_is_omitted_in_both_contexts() {
    for mode in [TopNavRenderMode::Default, TopNavRenderMode::Drawer] {
        let html = render_element(rsx! {
            TopNavRenderProvider { mode,
                TopNavMegaMenuItem { title: "Reports", href: "/reports", description: "" }
            }
        });
        assert!(
            html.contains("Reports") && html.contains("href=\"/reports\""),
            "{html}"
        );
        assert!(
            !html.contains("__description") && !html.contains("__icon"),
            "{html}"
        );
        assert_eq!(
            html.contains("astryx-top-nav-mega-menu-item--drawer"),
            mode == TopNavRenderMode::Drawer,
            "{html}"
        );
    }
}

#[test]
fn custom_link_retains_destination_and_rich_content_in_both_contexts() {
    for mode in [TopNavRenderMode::Default, TopNavRenderMode::Drawer] {
        // Construct the callback prop inside a component's Dioxus runtime.
        let mut dom = VirtualDom::new_with_props(
            |mode: TopNavRenderMode| {
                rsx! {
                    TopNavRenderProvider { mode,
                        TopNavMegaMenuItem {
                            title: "Storage",
                            description: "Object storage",
                            href: "/storage",
                            render_link: custom_link,
                            tabindex: "-1",
                            icon: rsx! { svg { "aria-hidden": "true" } },
                        }
                    }
                }
            },
            mode,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        for expected in [
            "data-custom-link=\"true\"",
            "href=\"/storage\"",
            "tabindex=\"-1\"",
            "astryx-top-nav-mega-menu-item__icon",
            "Storage",
            "Object storage",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        assert!(!html.contains("type=\"button\""), "{html}");
    }
}
