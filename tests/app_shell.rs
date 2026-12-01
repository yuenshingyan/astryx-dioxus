use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AppShell, AppShellBreakpoint, AppShellMobileConfig, AppShellMobileContent, AppShellMobileNav,
    AppShellVariant, LayoutHeight, SideNav, SpacingStep, TopNav, TopNavMegaMenu,
};

fn render_shell(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn layout_boundary_is_on_the_shell_root() {
    let html = render_shell(|| rsx! { AppShell { class: "caller-shell", "Workspace" } });
    let root = html.split('>').next().unwrap();
    assert!(
        root.contains("class=\"astryx-app-shell astryx-layout-root caller-shell\""),
        "{html}"
    );
    assert_eq!(html.matches("astryx-layout-root").count(), 1, "{html}");
}

#[test]
fn skip_link_targets_main_with_or_without_navigation() {
    let html = render_shell(|| {
        rsx! {
            AppShell { variant: AppShellVariant::Section, top_nav: rsx! { TopNav { label: "Global" } },
                side_nav: rsx! { SideNav { label: "Pages", "Destinations" } },
                banner: rsx! { "Announcement" },
                h1 { "Workspace" }
            }
            AppShell { height: LayoutHeight::Auto, "Standalone content" }
        }
    });
    let targets: Vec<_> = html
        .split("href=\"#")
        .skip(1)
        .map(|tail| tail.split('"').next().unwrap())
        .collect();
    assert_eq!(targets.len(), 2, "{html}");
    assert_ne!(targets[0], targets[1]);
    for id in targets {
        assert!(html.contains(&format!("id=\"{id}\"")), "{html}");
    }
    assert_eq!(html.matches("role=\"main\"").count(), 2, "{html}");
    assert_eq!(html.matches("role=\"banner\"").count(), 1, "{html}");
    assert!(html.contains("aria-label=\"Global\""), "{html}");
    assert!(html.contains("aria-label=\"Pages\""), "{html}");
    assert_eq!(html.matches("<h1>").count(), 1, "{html}");
    let skip = html.find("Skip to content").unwrap();
    let banner = html.find("Announcement").unwrap();
    assert!(skip < banner, "{html}");
}

#[test]
fn defaults_to_elevated_unpadded_fill() {
    let html = render_shell(|| rsx! { AppShell { "Content" } });
    for attribute in [
        "data-variant=\"elevated\"",
        "data-height=\"fill\"",
        "astryx-layout-content--scrollable",
        "--_layout-content-padding:var(--spacing-0);",
    ] {
        assert!(html.contains(attribute), "Missing {attribute}: {html}");
    }
    let main = html
        .split('>')
        .find(|tag| tag.contains("role=\"main\""))
        .unwrap();
    assert!(
        main.split_ascii_whitespace()
            .any(|attribute| { matches!(attribute, "tabindex=-1" | "tabindex=\"-1\"") }),
        "The main region must accept programmatic focus: {html}"
    );
}

#[test]
fn section_draws_navigation_dividers_and_preserves_fractional_padding() {
    let html = render_shell(|| {
        rsx! {
            AppShell { variant: AppShellVariant::Section, height: LayoutHeight::Auto,
                content_padding: SpacingStep::OneAndHalf,
                top_nav: rsx! { TopNav {} }, side_nav: rsx! { SideNav { "Destinations" } },
                "Content"
            }
        }
    });
    for attribute in [
        "data-variant=\"section\"",
        "data-height=\"auto\"",
        "data-divider=\"true\"",
        "astryx-layout-panel--divider",
        "--_layout-content-padding:var(--spacing-1-5);",
    ] {
        assert!(html.contains(attribute), "Missing {attribute}: {html}");
    }
    assert!(
        !html.contains("astryx-layout-content--scrollable"),
        "{html}"
    );
}

#[test]
fn mobile_hint_renders_mega_menu_as_a_drawer_disclosure() {
    let html = render_shell(|| {
        rsx! {
            AppShell {
                mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                    default_is_mobile: true,
                    ..AppShellMobileConfig::default()
                }),
                top_nav: rsx! { TopNav {
                    TopNavMegaMenu { label: "Resources", items: rsx! { a { href: "#guide", "Guide" } } }
                } },
                "Content"
            }
        }
    });
    assert!(
        html.contains("astryx-top-nav-mega-menu__drawer-items"),
        "{html}"
    );
    assert!(!html.contains("popover=\"manual\""), "{html}");
    assert_eq!(html.matches(">Resources").count(), 1, "{html}");
}

#[test]
fn none_breakpoint_ignores_the_mobile_hint_and_controlled_open_state() {
    let html = render_shell(|| {
        rsx! {
            AppShell {
                mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                    breakpoint: AppShellBreakpoint::None,
                    default_is_mobile: true,
                    is_open: Some(true),
                    ..AppShellMobileConfig::default()
                }),
                side_nav: rsx! { SideNav { "Destinations" } },
                "Content"
            }
        }
    });
    assert!(html.contains("astryx-app-shell-side"), "{html}");
    assert!(!html.contains("data-mobile-width"), "{html}");
    assert!(!html.contains("<dialog"), "{html}");
}

#[test]
fn configured_mobile_content_replaces_the_default_drawer_and_can_hide_the_toggle() {
    let html = render_shell(|| {
        rsx! {
            AppShell {
                mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                    default_is_mobile: true,
                    has_toggle: false,
                    is_open: Some(true),
                    content: Some(AppShellMobileContent::Children(rsx! { "Configured destinations" })),
                    ..AppShellMobileConfig::default()
                }),
                side_nav: rsx! { SideNav { "Default destinations" } },
                "Content"
            }
        }
    });
    assert!(
        html.contains("<dialog") && html.contains("data-open=\"true\""),
        "{html}"
    );
    assert!(html.contains("Configured destinations"), "{html}");
    assert!(
        !html.contains("Default destinations") && !html.contains("aria-controls"),
        "{html}"
    );
}

#[test]
fn disabled_and_custom_nav_leave_drawer_ownership_with_the_caller() {
    let disabled = render_shell(|| {
        rsx! {
            AppShell { mobile_nav: AppShellMobileNav::Disabled,
                top_nav: rsx! { TopNav { label: "Global" } }, "Content"
            }
        }
    });
    assert!(
        !disabled.contains("<dialog") && !disabled.contains("aria-controls"),
        "{disabled}"
    );

    let custom = render_shell(|| {
        rsx! {
            AppShell { mobile_nav: AppShellMobileNav::Custom(rsx! { dialog { "Caller drawer" } }), "Content" }
        }
    });
    assert!(
        custom.contains("<dialog") && custom.contains("Caller drawer"),
        "{custom}"
    );
    assert!(!custom.contains("aria-controls"), "{custom}");
}
