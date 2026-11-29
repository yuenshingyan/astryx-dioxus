use dioxus::prelude::*;

use astryx_dioxus::{
    MobileNav, TopNav, TopNavHeading, TopNavItem, TopNavMegaMenu, TopNavMegaMenuFeaturedCard,
    TopNavMegaMenuItem, TopNavRenderMode, TopNavRenderProvider,
};

const ROCKET: &str = "M9 15c-1.5 0-3.5 1.5-4 4.5 3-.5 4.5-2.5 4.5-4M7 12l5 5m-5-5-3.5-.5L8 7h4m0 10 .5 3.5L17 16v-4M7 12c4-6 8-9 14-9 0 6-3 10-9 14m5-10a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3";
const BOOK: &str = "M12 6C9 4 6 4 3 5v14c3-1 6-1 9 1 3-2 6-2 9-1V5c-3-1-6-1-9 1Zm0 0v14";
const CODE: &str = "m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16";
const SHIELD: &str = "M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Zm-3-10 2 2 4-4";
const SEARCH: &str = "M21 21l-5.2-5.2M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z";

#[component]
fn Glyph(path: &'static str) -> Element {
    rsx! {
        svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
            stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: path }
        }
    }
}

#[component]
fn Products(#[props(default)] has_featured: bool) -> Element {
    let featured = has_featured.then(|| rsx! {
        TopNavMegaMenuFeaturedCard {
            title: "What's New", description: "Check out our latest features and improvements in the Q2 release.",
            link_label: "Read the changelog", link_href: "#mega-changelog",
        }
    });
    rsx! {
        TopNavMegaMenu { label: "Products", featured,
            items: rsx! {
                TopNavMegaMenuItem { title: "Deploy", description: "Ship to production in seconds", href: "#mega-deploy", icon: rsx! { Glyph { path: ROCKET } } }
                TopNavMegaMenuItem { title: "Documentation", description: "Guides, references, and tutorials", href: "#mega-docs", icon: rsx! { Glyph { path: BOOK } } }
                if has_featured {
                    TopNavMegaMenuItem { title: "API", description: "Programmatic access to all features", href: "#mega-api", icon: rsx! { Glyph { path: CODE } } }
                    TopNavMegaMenuItem { title: "Security", description: "Enterprise-grade protection", href: "#mega-security", icon: rsx! { Glyph { path: SHIELD } } }
                }
            },
        }
    }
}

#[component]
fn CustomSlotsAndDelays() -> Element {
    let mut transitions = use_signal(String::new);
    rsx! {
        section { id: "top-nav-mega-menu-custom-slots",
            h3 { "Custom slots and hover delays" }
            div { style: "max-inline-size:600px",
                TopNav { label: "Custom slot navigation",
                    start_content: rsx! {
                        TopNavMegaMenu { label: "Resources", delay: 320, hide_delay: 420,
                            items: rsx! { a { href: "#mega-docs", "Documentation index" } },
                            featured: rsx! { aside { "Latest resources" } },
                            on_open_change: move |is_open| transitions.write().push_str(if is_open { " open" } else { " closed" }),
                        }
                    },
                }
            }
            p { "Hover: 320 ms to open, 420 ms to close." }
            p { "Visibility changes:" output { "{transitions}" } }
        }
    }
}

#[component]
pub(super) fn TopNavMegaMenuExamples() -> Element {
    let mut drawer_open = use_signal(|| false);
    rsx! {
        section { id: "top-nav-mega-menu-examples",
            h2 { "Top Nav Mega Menu" }
            div { style: "max-inline-size:600px",
                TopNav { label: "Mega menu demo", heading: rsx! { TopNavHeading { heading: "DevTools" } },
                    start_content: rsx! {
                        TopNavItem { label: "Overview", href: "#top-nav-mega-menu-examples", is_selected: true }
                        Products { has_featured: true }
                    },
                    end_content: rsx! { Glyph { path: SEARCH } },
                }
            }
            h3 { "TopNavMegaMenu — Basic" }
            div { style: "max-inline-size:600px",
                TopNav { label: "Main navigation", heading: rsx! { TopNavHeading { heading: "DevTools" } },
                    start_content: rsx! {
                        TopNavItem { label: "Overview", href: "#top-nav-mega-menu-examples", is_selected: true }
                        Products {}
                    },
                }
            }
            CustomSlotsAndDelays {}
            h3 { "Drawer presentation" }
            button { r#type: "button", "aria-expanded": drawer_open().to_string(),
                "aria-controls": "mega-menu-demo-drawer", onclick: move |_| drawer_open.set(true),
                "Open navigation drawer"
            }
            MobileNav { id: "mega-menu-demo-drawer", is_open: drawer_open(), on_open_change: move |next| drawer_open.set(next),
                TopNavRenderProvider { mode: TopNavRenderMode::Drawer, Products { has_featured: true } }
            }
            p { id: "mega-deploy", "Deploy" }
            p { id: "mega-docs", "Documentation" }
            p { id: "mega-api", "API" }
            p { id: "mega-security", "Security" }
            p { id: "mega-changelog", "Changelog" }
        }
    }
}
