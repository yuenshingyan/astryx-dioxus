use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, TopNav, TopNavHeading, TopNavItem, TopNavMenu, TopNavMenuItemData,
};

const CHART: &str = "M3 3v18h18M8 17v-4m5 4V9m5 8V5";
const USERS: &str = "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2m20 0v-2a4 4 0 0 0-3-3.9M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0Zm4-4a4 4 0 0 1 0 8";
const SETTINGS: &str = "m10 2-1 3-2 1-3-1-2 4 2 2v2l-2 2 2 4 3-1 2 1 1 3h4l1-3 2-1 3 1 2-4-2-2v-2l2-2-2-4-3 1-2-1-1-3Zm5 10a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z";
const SEARCH: &str = "M21 21l-5.2-5.2M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z";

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

fn analytics(href: &str) -> TopNavMenuItemData {
    destination(
        "Analytics",
        "View traffic and engagement metrics",
        CHART,
        href,
    )
}

fn settings(href: &str) -> TopNavMenuItemData {
    destination("Settings", "Configure your workspace", SETTINGS, href)
}

fn destination(
    title: &str,
    description: &str,
    path: &'static str,
    href: &str,
) -> TopNavMenuItemData {
    TopNavMenuItemData {
        title: title.into(),
        description: Some(description.into()),
        href: Some(href.into()),
        icon: Some(rsx! { Glyph { path } }),
        onclick: None,
        should_keep_open: false,
    }
}

#[component]
fn TopNavMenuShowcase() -> Element {
    let items = vec![
        analytics("#tools-analytics"),
        destination(
            "Team Members",
            "Manage your team and permissions",
            USERS,
            "#tools-team",
        ),
        settings("#tools-settings"),
    ];
    rsx! {
        div { style: "width:600px;max-inline-size:100%",
            TopNav { label: "Menu demo", heading: rsx! { TopNavHeading { heading: "Platform" } },
                start_content: rsx! {
                    TopNavItem { label: "Home", href: "#top-nav-menu-examples", is_selected: true }
                    TopNavMenu { label: "Tools", items }
                },
                end_content: rsx! {
                    Button { id: "tools-search", label: "Search", variant: ButtonVariant::Ghost,
                        is_icon_only: true, icon: rsx! { Glyph { path: SEARCH } } }
                },
            }
        }
        p { id: "tools-analytics", "Analytics" }
        p { id: "tools-team", "Team Members" }
        p { id: "tools-settings", "Settings" }
    }
}

#[component]
fn TopNavMenuBasic() -> Element {
    let items = vec![
        analytics("#tools-basic-analytics"),
        settings("#tools-basic-settings"),
    ];
    rsx! {
        section { id: "top-nav-menu-basic",
            h3 { "TopNavMenu — Basic" }
            div { style: "width:600px;max-inline-size:100%",
                TopNav { label: "Main navigation", heading: rsx! { TopNavHeading { heading: "Platform" } },
                    start_content: rsx! {
                        TopNavItem { label: "Home", href: "#top-nav-menu-basic", is_selected: true }
                        TopNavMenu { label: "Tools", items }
                    },
                }
            }
            p { id: "tools-basic-analytics", "Analytics" }
            p { id: "tools-basic-settings", "Settings" }
        }
    }
}

#[component]
pub(super) fn TopNavMenuExamples() -> Element {
    rsx! {
        section { id: "top-nav-menu-examples",
            h2 { "Top Nav Menu" }
            TopNavMenuShowcase {}
            TopNavMenuBasic {}
        }
    }
}
