use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShell, AppShellMobileConfig, AppShellMobileNav, AppShellMobileProvider, AppShellMobileState,
    MobileNavToggle, SideNav, use_app_shell_mobile, use_media_query,
};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

#[component]
fn OutsideProviderProbe() -> Element {
    let state = use_app_shell_mobile();
    assert!(!state.is_mobile);
    assert!(!state.is_mobile_nav_enabled);
    assert!(!state.is_mobile_nav_open);
    assert_eq!(state.mobile_nav_id, None);
    // The Rust API represents an unavailable callback as None, rather than
    // allocating the upstream default no-op function. Use the public call idiom.
    assert!(state.toggle_mobile_nav.is_none());
    for _ in 0..3 {
        if let Some(toggle) = state.toggle_mobile_nav {
            toggle.call(());
        }
    }
    let after = use_app_shell_mobile();
    assert!(after == state);
    rsx! { p { "Safe outside AppShell" } MobileNavToggle {} }
}

#[test]
fn outside_provider_defaults_and_optional_toggle_are_safe() {
    let html = render_app(OutsideProviderProbe);
    assert!(html.contains("<p>Safe outside AppShell</p>"), "{html}");
    assert!(!html.contains("<button"), "{html}");
    assert!(!html.contains("aria-controls"), "{html}");
}

#[test]
fn sibling_provider_does_not_leak_mobile_state_into_outside_consumer() {
    let html = render_app(|| {
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState {
                is_mobile: true,
                is_mobile_nav_enabled: true,
                is_mobile_nav_open: true,
                mobile_nav_id: Some("owned-drawer".into()),
                ..Default::default()
            },
                MobileNavToggle {}
            }
            OutsideProviderProbe {}
        }
    });
    assert_eq!(html.matches("data-testid=\"mobile-nav-toggle\"").count(), 1);
    assert!(html.contains("aria-controls=\"owned-drawer\""), "{html}");
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(html.contains("<p>Safe outside AppShell</p>"), "{html}");
}

#[test]
fn standard_shell_trigger_is_mobile_nav_toggle_linked_to_managed_drawer() {
    let html = render_app(|| {
        rsx! {
            AppShell {
                side_nav: rsx! { SideNav { "Destinations" } },
                mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                    default_is_mobile: true,
                    ..Default::default()
                }),
                "Content"
            }
        }
    });
    assert_eq!(html.matches("data-testid=\"mobile-nav-toggle\"").count(), 1);
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    let drawer_id = html
        .split("aria-controls=\"")
        .nth(1)
        .and_then(|tail| tail.split('"').next())
        .expect("standard trigger must identify the controlled drawer");
    let dialog_tag = html
        .split("<dialog")
        .nth(1)
        .and_then(|tail| tail.split('>').next())
        .expect("mobile shell must render a dialog");
    assert!(
        dialog_tag.contains(&format!("id=\"{drawer_id}\"")),
        "{html}"
    );
}

#[component]
fn IndependentResponsiveProbe() -> Element {
    let mobile = use_app_shell_mobile();
    let is_matching = use_media_query("(prefers-reduced-motion: reduce)");
    assert!(mobile.is_mobile);
    assert!(mobile.is_mobile_nav_enabled);
    assert!(
        !is_matching,
        "media query retains its own SSR false default"
    );
    rsx! { p { "Independent query: {is_matching}" } }
}

#[test]
fn unrelated_media_query_does_not_inherit_shell_mobile_hint() {
    let html = render_app(|| {
        rsx! {
            AppShellMobileProvider { state: AppShellMobileState {
                is_mobile: true,
                is_mobile_nav_enabled: true,
                ..Default::default()
            },
                IndependentResponsiveProbe {}
            }
        }
    });
    assert_eq!(html, "<p>Independent query: false</p>");
}
