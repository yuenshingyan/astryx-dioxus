use dioxus::prelude::*;

use astryx_dioxus::{
    AppShell, AppShellBreakpoint, AppShellMobileConfig, AppShellMobileContent, AppShellMobileNav,
    AppShellVariant, Banner, BannerContainer, BannerStatus, Button, ButtonVariant, Heading,
    HeadingLevel, NavIcon, Section, SideNav, SideNavHeading, SideNavItem, SideNavSection,
    SpacingStep, Text, TextType, TopNav, TopNavHeading, TopNavItem, TopNavMegaMenu,
    TopNavMegaMenuItem, VStack, use_app_shell_mobile,
};

const PREVIEW_HEIGHT: &str = "block-size:320px";

#[component]
fn ProductMark() -> Element {
    rsx! {
        NavIcon { icon: rsx! {
            svg { view_box: "0 0 24 24", width: "16", height: "16", fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
                path { d: "M12 3 3.5 7.5v9L12 21l8.5-4.5v-9L12 3Zm0 9 8.5-4.5M12 12l-8.5-4.5M12 12v9" }
            }
        } }
    }
}

#[component]
fn PageContent() -> Element {
    rsx! {
        VStack { gap: SpacingStep::Four,
            Heading { level: HeadingLevel::One, "Page Content" }
            Text { text_type: TextType::BODY,
                "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris."
            }
        }
    }
}

#[component]
fn AppSideNav(identifies_product: bool, #[props(default)] is_showcase: bool) -> Element {
    let header = identifies_product.then(|| rsx! {
        SideNavHeading { heading: "App Shell", heading_href: "#app-shell-examples", icon: rsx! { ProductMark {} } }
    });
    rsx! {
        SideNav { label: "Page navigation", header,
            SideNavSection { title: "Main", is_header_hidden: true,
                if is_showcase {
                    SideNavItem { label: "Home", href: "#app-shell-examples", is_selected: true }
                    SideNavItem { label: "Reports", href: "#app-shell-examples" }
                    SideNavItem { label: "Documents", href: "#app-shell-examples" }
                    SideNavItem { label: "Team", href: "#app-shell-examples" }
                } else {
                    SideNavItem { label: "Dashboard", href: "#app-shell-examples", is_selected: true }
                    SideNavItem { label: "Analytics", href: "#app-shell-examples" }
                    SideNavItem { label: "Projects", href: "#app-shell-examples" }
                }
            }
            if !is_showcase {
                SideNavSection { title: "Organization",
                    SideNavItem { label: "Team", href: "#app-shell-examples" }
                    SideNavItem { label: "Settings", href: "#app-shell-examples" }
                }
            }
        }
    }
}

#[component]
fn AppTopNav() -> Element {
    rsx! {
        TopNav { label: "Main navigation", heading: rsx! {
            TopNavHeading { heading: "App Shell", logo: rsx! { ProductMark {} } }
        },
            TopNavItem { label: "Home", href: "#app-shell-examples", is_selected: true }
            TopNavItem { label: "Products", href: "#app-shell-examples" }
            TopNavItem { label: "Docs", href: "#app-shell-examples" }
        }
    }
}

#[component]
fn CustomMobileTrigger() -> Element {
    let mobile = use_app_shell_mobile();
    let is_available = mobile.is_mobile && mobile.is_mobile_nav_enabled;
    rsx! {
        Button {
            label: if mobile.is_mobile_nav_open { "Close navigation" } else { "Open navigation" },
            variant: ButtonVariant::Secondary, is_disabled: !is_available,
            "aria-controls": mobile.mobile_nav_id.filter(|_| is_available),
            "aria-expanded": is_available.then_some(if mobile.is_mobile_nav_open { "true" } else { "false" }),
            onclick: move |_| { if is_available && let Some(toggle) = mobile.toggle_mobile_nav { toggle.call(()); } },
        }
        p {
            if !mobile.is_mobile_nav_enabled {
                "No AppShell mobile navigation context was detected."
            } else if !mobile.is_mobile {
                "Narrow the viewport to make the custom navigation trigger active."
            } else if mobile.is_mobile_nav_open {
                "Mobile nav is open."
            } else {
                "Mobile nav is closed."
            }
        }
    }
}

#[component]
fn CustomMobileTriggerExample() -> Element {
    let mut is_open = use_signal(|| false);
    let on_open_change = use_callback(move |next: bool| is_open.set(next));
    rsx! {
        AppShell {
            class: "app-shell-custom-trigger-example", content_padding: SpacingStep::Six, style: PREVIEW_HEIGHT,
            side_nav: rsx! { AppSideNav { identifies_product: true } },
            mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                has_toggle: false,
                is_open: Some(is_open()),
                on_open_change: Some(on_open_change),
                ..AppShellMobileConfig::default()
            }),
            h1 { "Custom navigation" }
            CustomMobileTrigger {}
        }
    }
}

// Supplemental contract fixtures are separate from the seven pinned catalog arrangements.
#[component]
fn ClosureMobileExamples() -> Element {
    let mut is_open = use_signal(|| false);
    let mut can_change = use_signal(|| false);
    let mut last_request = use_signal(|| "none");
    let on_open_change = use_callback(move |next: bool| {
        last_request.set(if next { "open" } else { "close" });
        if can_change() {
            is_open.set(next);
        }
    });
    rsx! {
        section { id: "app-shell-closure-examples",
            h3 { "AppShell mobile contract cases" }
            for (name, breakpoint, hint) in [
                ("sm", AppShellBreakpoint::Sm, false),
                ("md", AppShellBreakpoint::Md, true),
                ("lg", AppShellBreakpoint::Lg, false),
                ("xl", AppShellBreakpoint::Xl, true),
                ("2xl", AppShellBreakpoint::TwoXl, false),
                ("none", AppShellBreakpoint::None, true),
            ] {
                div { key: "{name}", "data-closure-breakpoint": name,
                    AppShell { style: "block-size:160px",
                        side_nav: rsx! { SideNav { label: "Breakpoint destinations",
                            a { href: "#app-shell-examples", "Destination" }
                        } },
                        mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                            breakpoint, default_is_mobile: hint,
                            ..AppShellMobileConfig::default()
                        }),
                        h1 { "Breakpoint {name}" }
                    }
                }
            }
            AppShell { class: "app-shell-closure-disabled", style: PREVIEW_HEIGHT,
                mobile_nav: AppShellMobileNav::Disabled,
                side_nav: rsx! { SideNav { "Disabled destinations" } },
                h1 { "Disabled mobile drawer" }
            }
            AppShell { class: "app-shell-closure-custom", style: PREVIEW_HEIGHT,
                mobile_nav: AppShellMobileNav::Custom(rsx! {
                    aside { "data-caller-drawer": "true", "Caller-owned drawer" }
                }),
                h1 { "Caller-owned mobile node" }
            }
            AppShell { class: "app-shell-closure-controlled", style: PREVIEW_HEIGHT,
                side_nav: rsx! { SideNav { "Replaced destinations" } },
                mobile_nav: AppShellMobileNav::Config(AppShellMobileConfig {
                    is_open: Some(is_open()), on_open_change: Some(on_open_change),
                    content: Some(AppShellMobileContent::Children(rsx! {
                        a { href: "#app-shell-examples", "Configured first link" }
                        button { "Configured last button" }
                    })),
                    ..AppShellMobileConfig::default()
                }),
                h1 { "Controlled drawer requests" }
                button { "data-allow-change": "true", onclick: move |_| can_change.set(true), "Allow changes" }
                output { "data-last-request": "true", "{last_request}" }
            }
            for kind in ["button", "form", "nested"] {
                div { key: "{kind}", "data-closure-focus": kind,
                    AppShell { style: "block-size:180px",
                        mobile_nav: AppShellMobileNav::Disabled,
                        side_nav: rsx! { SideNav {
                            a { href: "#app-shell-examples", "Before main" }
                        } },
                        h1 { "Keyboard entry: {kind}" }
                        if kind == "form" {
                            input { aria_label: "Earlier input" }
                        }
                        if kind == "nested" {
                            div { style: "overflow:auto;block-size:40px",
                                button { "Nested first button" }
                                div { style: "block-size:200px" }
                            }
                        } else {
                            button { "First native button" }
                        }
                        div { "data-overflow-filler": "true", style: "block-size:400px" }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn AppShellExamples() -> Element {
    rsx! {
        section { id: "app-shell-examples",
            h2 { "AppShell" }
            AppShell { variant: AppShellVariant::Section, content_padding: SpacingStep::Four,
                style: PREVIEW_HEIGHT,
                top_nav: rsx! {
                    TopNav { label: "Workspace global navigation", heading: rsx! { TopNavHeading { heading: "Workspace" } },
                        TopNavMegaMenu { label: "Resources", items: rsx! {
                            TopNavMegaMenuItem { title: "Workspace guide", href: "#app-shell-examples" }
                        } }
                    }
                },
                side_nav: rsx! {
                    SideNav { label: "Workspace page navigation",
                        SideNavItem { label: "Dashboard", href: "#app-shell-examples", is_selected: true }
                        SideNavItem { label: "Projects", href: "#app-shell-examples" }
                    }
                },
                h1 { "Workspace overview" }
                a { href: "#app-shell-inset-example", "Workspace layout notes" }
                for index in 1..=16 { p { key: "{index}", "Project {index}" } }
            }
            h3 { "App Shell" }
            AppShell { content_padding: SpacingStep::Six, style: PREVIEW_HEIGHT,
                side_nav: rsx! { AppSideNav { identifies_product: true, is_showcase: true } },
                PageContent {}
            }
            h3 { "AppShell — Content Only" }
            AppShell { content_padding: SpacingStep::Six, style: PREVIEW_HEIGHT, PageContent {} }
            h3 { "useAppShellMobile — Custom Mobile Trigger" }
            CustomMobileTriggerExample {}
            h3 { "AppShell — Side Nav Only" }
            AppShell { content_padding: SpacingStep::Six, style: PREVIEW_HEIGHT,
                side_nav: rsx! { AppSideNav { identifies_product: true } },
                PageContent {}
            }
            h3 { "AppShell — Top Nav Only" }
            AppShell { content_padding: SpacingStep::Six, style: PREVIEW_HEIGHT,
                top_nav: rsx! { AppTopNav {} },
                PageContent {}
            }
            h3 { "AppShell — Top Nav with Side Nav" }
            AppShell { content_padding: SpacingStep::Six, style: PREVIEW_HEIGHT,
                top_nav: rsx! { AppTopNav {} },
                side_nav: rsx! { AppSideNav { identifies_product: false } },
                PageContent {}
            }
            h3 { "AppShell — With Banner" }
            AppShell { content_padding: SpacingStep::Six, style: PREVIEW_HEIGHT,
                top_nav: rsx! { AppTopNav {} },
                side_nav: rsx! { AppSideNav { identifies_product: false } },
                banner: rsx! {
                    Banner { status: BannerStatus::INFO, container: BannerContainer::SECTION,
                        title: "System maintenance scheduled", is_dismissable: true,
                        description: rsx! { "The system will undergo maintenance tonight at 10pm UTC." },
                    }
                },
                PageContent {}
            }
            ClosureMobileExamples {}
            div { id: "app-shell-inset-example",
                Section { padding: SpacingStep::Six,
                    h3 { "Shell inside a padded Section" }
                    AppShell { style: "block-size:160px",
                        Section { "Uses the default Section inset" }
                    }
                    Section { "Inherits the enclosing Section inset" }
                }
            }
        }
    }
}
