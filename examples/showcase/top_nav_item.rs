use dioxus::prelude::*;

use astryx_dioxus::{Icon, TopNav, TopNavHeading, TopNavItem};

#[component]
fn HomeIcon() -> Element {
    rsx! {
        svg { width: "16", height: "16", view_box: "0 0 24 24", fill: "none",
            stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
            path { stroke_linecap: "round", stroke_linejoin: "round",
                d: "m2.25 12 8.954-8.955c.44-.439 1.152-.439 1.591 0L21.75 12M4.5 9.75v10.125c0 .621.504 1.125 1.125 1.125H9.75v-4.875c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125V21h4.125c.621 0 1.125-.504 1.125-1.125V9.75M8.25 21h8.25",
            }
        }
    }
}

#[component]
fn TopNavItemBasic() -> Element {
    let href = "#top-nav-item-basic";
    rsx! {
        section { id: "top-nav-item-basic",
            h3 { "TopNavItem — Basic" }
            TopNav { label: "Main navigation",
                heading: rsx! { TopNavHeading { heading: "App" } },
                start_content: rsx! {
                    TopNavItem { label: "Dashboard", href, is_selected: true }
                    TopNavItem { label: "Projects", href }
                    TopNavItem { label: "Reports", href }
                },
            }
        }
    }
}

#[component]
fn TopNavItemShowcase() -> Element {
    let href = "#top-nav-item-showcase";
    rsx! {
        section { id: "top-nav-item-showcase",
            h3 { "Top Nav Item" }
            TopNav { label: "Navigation items demo", style: "width:600px;max-width:100%",
                heading: rsx! { TopNavHeading { heading: "App" } },
                start_content: rsx! {
                    TopNavItem { label: "Dashboard", href, is_selected: true, icon: rsx! { HomeIcon {} } }
                    TopNavItem { label: "Projects", href }
                    TopNavItem { label: "Reports", href }
                    TopNavItem { label: "Archived", href, is_disabled: true }
                },
                end_content: rsx! { Icon { icon: "search" } },
            }
        }
    }
}

#[component]
pub(super) fn TopNavItemExamples() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        section { id: "top-nav-item-examples",
            h2 { "TopNavItem" }
            TopNavItemBasic {}
            TopNavItemShowcase {}
            section { id: "top-nav-item-interactions",
                h3 { "Icon-only links, custom content, and actions" }
                TopNav { label: "Navigation item interactions",
                    start_content: rsx! {
                        TopNavItem { label: "Open Basic example", href: "#top-nav-item-basic", is_icon_only: true, icon: rsx! { HomeIcon {} } }
                        TopNavItem { label: "Project overview", href: "#top-nav-item-showcase",
                            strong { "All projects" }
                        }
                        TopNavItem { label: "Disabled destination", href: "#top-nav-item-basic", target: "_blank",
                            is_disabled: true, onclick: move |_| count += 1,
                        }
                        TopNavItem { label: "Refresh", onclick: move |_| count += 1 }
                    },
                }
                output { id: "top-nav-item-count", "{count}" }
            }
        }
    }
}
