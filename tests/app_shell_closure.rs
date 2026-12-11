use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShell, AppShellBreakpoint, AppShellMobileConfig, AppShellMobileContent, AppShellMobileNav,
    SideNav, SpacingStep,
};

fn breakpoint_fixture((breakpoint, hint): (AppShellBreakpoint, bool)) -> Element {
    rsx! {
        AppShell {
            mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                breakpoint,
                default_is_mobile: hint,
                ..AppShellMobileConfig::default()
            }),
            side_nav: rsx! { SideNav { "SSR destinations" } },
            "Caller content without a heading"
        }
    }
}

#[test]
fn all_breakpoints_preserve_ssr_hint_except_none() {
    for (breakpoint, width) in [
        (AppShellBreakpoint::Sm, Some(640)),
        (AppShellBreakpoint::Md, Some(768)),
        (AppShellBreakpoint::Lg, Some(1024)),
        (AppShellBreakpoint::Xl, Some(1280)),
        (AppShellBreakpoint::TwoXl, Some(1536)),
        (AppShellBreakpoint::None, None),
    ] {
        for hint in [false, true] {
            let mut dom = VirtualDom::new_with_props(breakpoint_fixture, (breakpoint, hint));
            dom.rebuild_in_place();
            let html = render(&dom);
            let is_mobile = hint && width.is_some();
            assert_eq!(html.contains("<dialog"), is_mobile, "{html}");
            assert_eq!(html.contains("astryx-app-shell-side"), !is_mobile, "{html}");
            assert_eq!(
                html.contains("data-testid=\"mobile-nav-toggle\""),
                is_mobile,
                "{html}"
            );
            if let Some(width) = width {
                assert!(
                    html.contains(&format!("data-mobile-width={width} ")),
                    "{html}"
                );
            } else {
                assert!(!html.contains("data-mobile-width"), "{html}");
            }
            assert_eq!(html.matches("role=\"main\"").count(), 1, "{html}");
            assert!(
                !html.contains("<h1"),
                "The caller owns the page heading: {html}"
            );
        }
    }
    assert!(AppShellBreakpoint::default() == AppShellBreakpoint::Md);
}

#[test]
fn content_only_preserves_full_bleed_and_catalog_padding_without_navigation() {
    for (padding, token) in [(SpacingStep::Zero, "0"), (SpacingStep::Six, "6")] {
        for hint in [false, true] {
            let mut dom = VirtualDom::new_with_props(content_only_fixture, (padding, hint));
            dom.rebuild_in_place();
            let html = render(&dom);
            assert_eq!(html.matches("role=\"main\"").count(), 1, "{html}");
            assert!(html.contains("<h1>Caller auth content</h1>"), "{html}");
            assert!(
                html.contains(&format!(
                    "--_layout-content-padding:var(--spacing-{token});"
                )),
                "{html}"
            );
            for absent in [
                "role=\"banner\"",
                "<nav",
                "<dialog",
                "mobile-nav-toggle",
                "astryx-app-shell-side",
                "data-content-corner",
            ] {
                assert!(!html.contains(absent), "Unexpected {absent}: {html}");
            }
        }
    }
}

fn content_only_fixture((padding, hint): (SpacingStep, bool)) -> Element {
    rsx! {
        AppShell {
            content_padding: padding,
            mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                default_is_mobile: hint,
                ..AppShellMobileConfig::default()
            }),
            h1 { "Caller auth content" }
        }
    }
}

fn replacement_drawer_fixture() -> Element {
    rsx! {
        AppShell {
            mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                default_is_mobile: true,
                content: Some(AppShellMobileContent::Drawer(rsx! {
                    aside { "Replacement drawer root" }
                })),
                ..AppShellMobileConfig::default()
            }),
            // Keep the header independent of SideNav's mobile identity so this
            // assertion isolates replacement of drawer destinations.
            top_nav: rsx! { nav { "Retained top navigation" } },
            side_nav: rsx! { SideNav { "Must be replaced" } },
            "Content"
        }
    }
}

#[test]
fn configured_drawer_root_is_not_wrapped_in_a_second_dialog() {
    let mut dom = VirtualDom::new(replacement_drawer_fixture);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("<aside>Replacement drawer root</aside>"),
        "{html}"
    );
    assert!(!html.contains("<dialog"), "{html}");
    assert!(html.contains("Retained top navigation"), "{html}");
    assert!(!html.contains("Must be replaced"), "{html}");
    assert!(!html.contains("astryx-app-shell-side"), "{html}");
    assert!(html.contains("data-testid=\"mobile-nav-toggle\""), "{html}");
}
