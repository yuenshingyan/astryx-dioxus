use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Icon, IconSize, NavIcon, ToastOptions, ToastViewport, TopNav,
    TopNavHeading, TopNavItem, TopNavMegaMenu, TopNavMegaMenuFeaturedCard, TopNavMegaMenuItem,
    TopNavMenu, TopNavMenuItemData, use_toast,
};

const WORKSPACE: Asset = asset!("/tests/fixtures/overlay/light-working-horizontal-1.png");
const CUBE: &str = "M12 2 3 7v10l9 5 9-5V7l-9-5ZM3 7l9 5 9-5m-9 5v10M7.5 4.5l9 5";
const SEARCH: &str = "M21 21l-5.2-5.2M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z";
const BELL: &str = "M5 9a7 7 0 0 1 14 0v4l2 3v1H3v-1l2-3V9Zm4 11a3 3 0 0 0 6 0";
const PROFILE: &str = "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0ZM15 9a3 3 0 1 1-6 0 3 3 0 0 1 6 0ZM5 19a7.5 7.5 0 0 1 14 0";
const HOME: &str = "m2 11 10-9 10 9M5 9v12h5v-7h4v7h5V9";
const DOCUMENT: &str = "M5 2h9l5 5v15H5V2Zm9 0v6h5M8 12h8m-8 4h8";
const CHART: &str = "M3 3v18h18M8 17v-4m5 4V9m5 8V5";
const SHIELD: &str = "M12 2 4 5v6c0 5 3 9 8 11 5-2 8-6 8-11V5l-8-3Zm-4 9 3 3 5-5";
const BOLT: &str = "m13 2-9 12h7l-1 8 10-12h-7l1-8Z";
const CODE: &str = "m8 6-6 6 6 6m8-12 6 6-6 6m-2-15-4 18";
const GLOBE: &str =
    "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0ZM2 12h20m-10-10a16 16 0 0 1 0 20 16 16 0 0 1 0-20Z";

#[component]
fn Glyph(path: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", width: "1em", height: "1em", fill: "none",
            stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
            stroke_linejoin: "round", "aria-hidden": "true",
            path { d: path }
        }
    }
}

#[component]
fn Brand(href: Option<&'static str>) -> Element {
    rsx! {
        TopNavHeading { heading: "My App", heading_href: href.map(str::to_owned),
            logo: rsx! { NavIcon { icon: rsx! { Icon { size: IconSize::Small, icon: rsx! { Glyph { path: CUBE } } } } } },
        }
    }
}

#[component]
fn Utility(label: &'static str, path: &'static str, message: &'static str) -> Element {
    let show = use_toast();
    rsx! {
        Button { label, variant: ButtonVariant::Ghost, is_icon_only: true,
            icon: rsx! { Glyph { path } },
            onclick: move |_| {
                if let Some(show) = &show {
                    show(ToastOptions::new(rsx! { "{message}" }));
                }
            },
        }
    }
}

#[component]
fn Search() -> Element {
    rsx! { Utility { label: "Search", path: SEARCH, message: "Demo: search would open here" } }
}

#[component]
fn Notifications() -> Element {
    rsx! { Utility { label: "Notifications", path: BELL, message: "Demo: your notifications would open here" } }
}

#[component]
fn Profile() -> Element {
    rsx! { Utility { label: "Profile", path: PROFILE, message: "Demo: your profile menu would open here" } }
}

#[component]
fn PrimaryLinks(href: &'static str) -> Element {
    rsx! {
        TopNavItem { label: "Home", href, is_selected: true }
        TopNavItem { label: "Products", href }
        TopNavItem { label: "About", href }
    }
}

#[component]
fn TopNavShowcase() -> Element {
    rsx! {
        section { "aria-labelledby": "top-nav-showcase-title",
            h3 { id: "top-nav-showcase-title", "Top Nav" }
            TopNav { id: "main-navigation-preview", label: "Main navigation", style: "width:600px;max-width:100%",
                heading: rsx! { Brand {} },
                start_content: rsx! { PrimaryLinks { href: "#top-nav-examples" } },
                end_content: rsx! { Search {} Notifications {} Profile {} },
            }
        }
    }
}

#[component]
fn TopNavCenteredNavigation() -> Element {
    rsx! {
        section { id: "top-nav-centered-navigation",
            h3 { "TopNav — Centered Navigation" }
            TopNav { label: "Centered navigation",
                heading: rsx! { Brand { href: "#top-nav-centered-navigation" } },
                center_content: rsx! { PrimaryLinks { href: "#top-nav-centered-navigation" } },
                end_content: rsx! { Search {} Profile {} },
            }
        }
    }
}

#[component]
fn TopNavEnterpriseDashboard() -> Element {
    rsx! {
        section { id: "top-nav-enterprise-dashboard",
            h3 { "TopNav — Enterprise Dashboard" }
            TopNav { label: "Enterprise dashboard navigation",
                heading: rsx! { Brand { href: "#top-nav-enterprise-dashboard" } },
                start_content: rsx! {
                    TopNavItem { label: "Dashboard", href: "#top-nav-enterprise-dashboard", is_selected: true,
                        icon: rsx! { Icon { size: IconSize::Small, icon: rsx! { Glyph { path: HOME } } } },
                    }
                    TopNavItem { label: "Reports", href: "#top-nav-enterprise-dashboard",
                        icon: rsx! { Icon { size: IconSize::Small, icon: rsx! { Glyph { path: DOCUMENT } } } },
                    }
                },
                end_content: rsx! {
                    Search {} Notifications {}
                    Button { href: "#top-nav-enterprise-dashboard", label: "Upgrade", variant: ButtonVariant::Primary }
                },
            }
        }
    }
}

fn menu_item(
    title: &str,
    description: Option<&str>,
    icon: Option<&'static str>,
    href: &str,
) -> TopNavMenuItemData {
    TopNavMenuItemData {
        title: title.into(),
        description: description.map(str::to_owned),
        icon: icon.map(|path| rsx! { Glyph { path } }),
        href: Some(href.into()),
        onclick: None,
        should_keep_open: false,
    }
}

#[component]
fn TopNavHoverMenu() -> Element {
    let href = "#top-nav-hover-menu";
    let products = vec![
        menu_item(
            "Analytics",
            Some("Track and analyze user behavior"),
            Some(CHART),
            href,
        ),
        menu_item(
            "Security",
            Some("Enterprise-grade protection"),
            Some(SHIELD),
            href,
        ),
        menu_item(
            "Automation",
            Some("Streamline your workflows"),
            Some(BOLT),
            href,
        ),
        menu_item(
            "Developer Tools",
            Some("APIs, SDKs, and CLI tools"),
            Some(CODE),
            href,
        ),
    ];
    rsx! {
        section { id: "top-nav-hover-menu",
            h3 { "TopNav — Hover Menu" }
            TopNav { label: "Product navigation",
                heading: rsx! { Brand { href } },
                start_content: rsx! {
                    TopNavItem { label: "Home", href, is_selected: true }
                    TopNavMenu { label: "Products", items: products }
                    TopNavItem { label: "Pricing", href }
                },
                end_content: rsx! { Profile {} },
            }
        }
    }
}

#[component]
fn TopNavMegaMenuExample() -> Element {
    let href = "#top-nav-marketing-navigation";
    rsx! {
        section { id: "top-nav-marketing-navigation",
            h3 { "TopNav — Mega Menu" }
            TopNav { label: "Marketing navigation",
                heading: rsx! { Brand { href } },
                start_content: rsx! {
                    TopNavMegaMenu { label: "Products",
                        items: rsx! {
                            TopNavMegaMenuItem { title: "Analytics", description: "Track and analyze user behavior across your apps", href,
                                icon: rsx! { Glyph { path: CHART } },
                            }
                            TopNavMegaMenuItem { title: "Security", description: "Enterprise-grade protection for your data", href,
                                icon: rsx! { Glyph { path: SHIELD } },
                            }
                            TopNavMegaMenuItem { title: "Automation", description: "Streamline workflows with intelligent tools", href,
                                icon: rsx! { Glyph { path: BOLT } },
                            }
                            TopNavMegaMenuItem { title: "Developer Tools", description: "APIs, SDKs, and CLI for integration", href,
                                icon: rsx! { Glyph { path: CODE } },
                            }
                            TopNavMegaMenuItem { title: "Global Network", description: "Low-latency edge infra in 40+ regions", href,
                                icon: rsx! { Glyph { path: GLOBE } },
                            }
                        },
                        featured: rsx! {
                            TopNavMegaMenuFeaturedCard { title: "What's new in v4.0",
                                description: "AI-powered analytics and real-time collaboration.",
                                image: WORKSPACE.to_string(), image_alt: "Team collaboration",
                                link_label: "Read the announcement", link_href: href,
                            }
                        },
                    }
                    TopNavItem { label: "Pricing", href }
                    TopNavItem { label: "Docs", href }
                },
                end_content: rsx! {
                    Button { label: "Sign in", href, variant: ButtonVariant::Ghost }
                    Button { label: "Get started", href, variant: ButtonVariant::Primary }
                },
            }
        }
    }
}

#[component]
fn TopNavMultipleDropdowns() -> Element {
    let href = "#top-nav-multiple-dropdowns";
    let products = vec![
        menu_item("Analytics", Some("Track behavior"), Some(CHART), href),
        menu_item(
            "Security",
            Some("Enterprise protection"),
            Some(SHIELD),
            href,
        ),
    ];
    let resources = ["Documentation", "API Reference", "Community Forum"]
        .into_iter()
        .map(|title| menu_item(title, None, None, href))
        .collect::<Vec<_>>();
    rsx! {
        section { id: "top-nav-multiple-dropdowns",
            h3 { "TopNav — Multiple Dropdowns" }
            TopNav { label: "Products and resources",
                heading: rsx! { Brand { href } },
                start_content: rsx! {
                    TopNavMenu { label: "Products", items: products }
                    TopNavMenu { label: "Resources", items: resources }
                    TopNavItem { label: "Pricing", href }
                },
            }
        }
    }
}

#[component]
fn TopNavWithLogo() -> Element {
    let href = "#top-nav-with-logo";
    rsx! {
        section { id: "top-nav-with-logo",
            h3 { "TopNav — With Logo" }
            TopNav { label: "Workspace navigation",
                heading: rsx! { Brand { href } },
                start_content: rsx! {
                    TopNavItem { label: "Overview", href, is_selected: true }
                    TopNavItem { label: "Analytics", href }
                    TopNavItem { label: "Reports", href }
                },
                end_content: rsx! { Profile {} },
            }
        }
    }
}

#[component]
pub(super) fn TopNavExamples() -> Element {
    rsx! {
        section { id: "top-nav-examples",
            h2 { "TopNav" }
            ToastViewport {
                TopNavShowcase {}
                TopNavCenteredNavigation {}
                TopNavEnterpriseDashboard {}
                TopNavHoverMenu {}
                TopNavMegaMenuExample {}
                TopNavMultipleDropdowns {}
                TopNavWithLogo {}
            }
            TopNav { id: "balanced-navigation-preview", label: "Project navigation", dir: "rtl",
                heading: rsx! { TopNavHeading { heading: "Project" } },
                center_content: rsx! { TopNavItem { label: "Overview", href: "#top-nav-examples" } },
                end_content: rsx! { Button { label: "Settings", variant: ButtonVariant::Ghost } },
            }
        }
    }
}
