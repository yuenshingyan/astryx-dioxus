use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShellMobileProvider, AppShellMobileState, IconEntry, InternationalizationProvider,
    MessagesByLocale, MobileNavToggle, register_icons,
};

#[test]
fn renders_only_when_mobile_navigation_is_available() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            MobileNavToggle { id: "no-provider" }
            AppShellMobileProvider { state: AppShellMobileState { is_mobile_nav_enabled: true, ..Default::default() }, MobileNavToggle { id: "desktop" } }
            AppShellMobileProvider { state: AppShellMobileState { is_mobile: true, ..Default::default() }, MobileNavToggle { id: "disabled" } }
        }
    });
    dom.rebuild_in_place();
    assert!(!render(&dom).contains("<button"));
}

#[test]
fn shell_owns_expanded_state_and_control_reference() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState {
                is_mobile: true, is_mobile_nav_enabled: true, is_mobile_nav_open: true,
                mobile_nav_id: Some("drawer".into()), ..Default::default()
            },
                MobileNavToggle { "aria-expanded": "false", "aria-controls": "wrong", "data-testid": "custom-toggle" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "aria-label=\"Open navigation\"",
        "aria-expanded=\"true\"",
        "aria-controls=\"drawer\"",
        "data-testid=\"custom-toggle\"",
        "data-variant=\"ghost\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("wrong"), "{html}");
}

#[test]
fn host_aria_label_names_the_toggle_only_when_label_is_empty() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState {
                is_mobile: true, is_mobile_nav_enabled: true, ..Default::default()
            },
                MobileNavToggle { label: "", "aria-label": "Open site navigation" }
                MobileNavToggle { label: "Open menu", "aria-label": "Ignored host label" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("aria-label=\"Open site navigation\""),
        "{html}"
    );
    assert!(html.contains("aria-label=\"Open menu\""), "{html}");
    assert!(!html.contains("Ignored host label"), "{html}");
    assert!(!html.contains("aria-label=\"\""), "{html}");
}

#[test]
fn only_an_omitted_label_uses_the_scoped_translation() {
    let mut dom = VirtualDom::new(|| {
        let messages = MessagesByLocale::from([(
            "fr".to_owned(),
            [(
                "@astryx.mobileNav.toggle.open".to_owned(),
                "Ouvrir la navigation".to_owned(),
            )]
            .into(),
        )]);
        rsx! {
            InternationalizationProvider { locale: "fr", messages,
                AppShellMobileProvider { state: AppShellMobileState {
                    is_mobile: true, is_mobile_nav_enabled: true, ..Default::default()
                },
                    MobileNavToggle { "aria-label": "Ignored host label" }
                    MobileNavToggle { label: "Open navigation" }
                    MobileNavToggle { label: "", "aria-label": "Menu du site" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for label in ["Ouvrir la navigation", "Open navigation", "Menu du site"] {
        assert_eq!(
            html.matches(&format!("aria-label=\"{label}\"")).count(),
            1,
            "{html}"
        );
    }
    assert!(!html.contains("Ignored host label"), "{html}");
}

#[test]
fn the_default_glyph_uses_the_shared_menu_icon() {
    register_icons([(
        "menu".to_owned(),
        IconEntry::Renderer(Rc::new(
            |_| rsx! { svg { "data-testid": "registered-menu" } },
        )),
    )])
    .expect("valid menu icon key");
    let mut dom = VirtualDom::new(|| {
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState {
                is_mobile: true, is_mobile_nav_enabled: true, ..Default::default()
            },
                MobileNavToggle {}
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-testid=\"registered-menu\""), "{html}");
}

#[test]
fn custom_content_and_host_attributes_reach_the_ghost_button() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState {
                is_mobile: true, is_mobile_nav_enabled: true, ..Default::default()
            },
                MobileNavToggle {
                    id: "page-menu", class: "custom-toggle", style: "margin-inline-start:4px",
                    "aria-describedby": "nav-hint", "data-analytics-id": "open-nav",
                    span { "data-testid": "custom-glyph" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (button, content) = html.split_once('>').expect("opening button tag");
    assert!(button.starts_with("<button "), "{html}");
    for expected in [
        "id=\"page-menu\"",
        "custom-toggle",
        "style=\"margin-inline-start:4px\"",
        "aria-describedby=\"nav-hint\"",
        "data-analytics-id=\"open-nav\"",
        "data-icon-only=\"true\"",
        "aria-expanded=\"false\"",
    ] {
        assert!(button.contains(expected), "missing {expected}: {html}");
    }
    assert!(!button.contains("aria-controls="), "{html}");
    assert!(content.contains("data-testid=\"custom-glyph\""), "{html}");
    assert!(!content.contains("<svg"), "{html}");
}
