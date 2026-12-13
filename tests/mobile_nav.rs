use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShellMobileProvider, AppShellMobileState, MobileNav, MobileNavSide, SideNavItem,
    SideNavSection,
};

#[test]
fn plain_title_names_dialog_and_navigation_by_default() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            MobileNav { header_text: "Workspace",
                p { "Arbitrary child" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(
        html.matches("aria-label=\"Workspace\"").count(),
        2,
        "{html}"
    );
    assert!(
        html.contains("<h2") && html.contains(">Workspace</h2>"),
        "{html}"
    );
    for expected in [
        "data-side=\"auto\"",
        "--_mobile-nav-width:320px",
        "aria-label=\"Close navigation\"",
        "<p>Arbitrary child</p>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn custom_header_overrides_text_without_overriding_explicit_label() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            MobileNav { header_text: "Not rendered", label: "Project menu", close_label: "Close project menu",
                header: rsx! { input { r#type: "search", "aria-label": "Find a project" } },
                side: MobileNavSide::End, width: 537,
                a { href: "#all-projects", "All projects" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        !html.contains("Not rendered") && !html.contains("<h2"),
        "{html}"
    );
    assert_eq!(
        html.matches("aria-label=\"Project menu\"").count(),
        2,
        "{html}"
    );
    for expected in [
        "type=\"search\"",
        "aria-label=\"Find a project\"",
        "aria-label=\"Close project menu\"",
        "data-side=\"end\"",
        "--_mobile-nav-width:537px",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn explicit_start_custom_logo_search_and_section_children_are_preserved() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            MobileNav { side: MobileNavSide::Start, width: 413, header_text: "Superseded",
                header: rsx! {
                    div {
                        img { src: "/logo.svg", alt: "Workspace logo" }
                        input { r#type: "search", "aria-label": "Search navigation" }
                    }
                },
                SideNavSection { title: "Projects",
                    SideNavItem { label: "Overview", href: "#overview" }
                }
                article { "Caller-owned arbitrary content" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "data-side=\"start\"",
        "--_mobile-nav-width:413px",
        "alt=\"Workspace logo\"",
        "type=\"search\"",
        "aria-label=\"Search navigation\"",
        "astryx-side-nav-section",
        "href=\"#overview\"",
        ">Overview</span>",
        "<article>Caller-owned arbitrary content</article>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("Superseded"), "{html}");
    assert!(!html.contains("<h2"), "{html}");
    assert_eq!(html.matches("aria-label=\"Navigation\"").count(), 2);
}

#[test]
fn explicit_standalone_open_state_does_not_require_app_shell() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            MobileNav { id: "standalone-open", is_open: true,
                on_open_change: move |_| {},
                p { "Open" }
            }
            MobileNav { id: "standalone-closed", is_open: false,
                on_open_change: move |_| {},
                p { "Closed" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let dialogs: Vec<_> = html
        .match_indices("<dialog")
        .map(|(start, _)| html[start..].split('>').next().unwrap())
        .collect();
    assert_eq!(dialogs.len(), 2);
    assert!(dialogs[0].contains("id=\"standalone-open\""), "{html}");
    assert!(dialogs[0].contains("data-open=\"true\""), "{html}");
    assert!(dialogs[1].contains("id=\"standalone-closed\""), "{html}");
    assert!(dialogs[1].contains("data-open=\"false\""), "{html}");
}

#[test]
fn mobile_context_supplies_open_state_and_drawer_id_when_omitted() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState {
                is_mobile: true, is_mobile_nav_enabled: true, is_mobile_nav_open: true,
                mobile_nav_id: Some("managed-drawer".into()), ..Default::default()
            },
                MobileNav { p { "Managed" } }
                MobileNav { id: "controlled-drawer", is_open: false, p { "Controlled" } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let dialogs: Vec<_> = html
        .match_indices("<dialog")
        .map(|(start, _)| html[start..].split('>').next().unwrap())
        .collect();
    assert_eq!(dialogs.len(), 2);
    assert!(
        dialogs[0].contains("id=\"managed-drawer\"") && dialogs[0].contains("data-open=\"true\""),
        "{html}"
    );
    assert!(
        dialogs[1].contains("id=\"controlled-drawer\"")
            && dialogs[1].contains("data-open=\"false\""),
        "{html}"
    );
    assert_eq!(
        html.matches("aria-label=\"Navigation\"").count(),
        4,
        "{html}"
    );
    assert!(!html.contains("<h2"), "{html}");
}
