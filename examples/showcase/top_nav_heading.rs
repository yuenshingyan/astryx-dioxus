use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, Icon, NavHeadingMenuItem, NavIcon, SpacingStep, TopNav, TopNavHeading, TopNavItem,
    VStack,
};

#[component]
fn AppIcon() -> Element {
    rsx! {
        svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
            path {
                stroke_linecap: "round", stroke_linejoin: "round",
                d: "M3.75 6A2.25 2.25 0 0 1 6 3.75h2.25A2.25 2.25 0 0 1 10.5 6v2.25a2.25 2.25 0 0 1-2.25 2.25H6a2.25 2.25 0 0 1-2.25-2.25V6ZM3.75 15.75A2.25 2.25 0 0 1 6 13.5h2.25a2.25 2.25 0 0 1 2.25 2.25V18a2.25 2.25 0 0 1-2.25 2.25H6A2.25 2.25 0 0 1 3.75 18v-2.25ZM13.5 6a2.25 2.25 0 0 1 2.25-2.25H18A2.25 2.25 0 0 1 20.25 6v2.25A2.25 2.25 0 0 1 18 10.5h-2.25a2.25 2.25 0 0 1-2.25-2.25V6ZM13.5 15.75a2.25 2.25 0 0 1 2.25-2.25H18a2.25 2.25 0 0 1 2.25 2.25V18A2.25 2.25 0 0 1 18 20.25h-2.25a2.25 2.25 0 0 1-2.25-2.25v-2.25Z",
            }
        }
    }
}

#[component]
pub(super) fn TopNavHeadingExamples() -> Element {
    let mut settings_activations = use_signal(|| 0);
    rsx! {
        section { id: "top-nav-heading-examples", "data-astryx-theme": "neutral",
            h2 { "TopNavHeading" }
            h3 { "TopNavHeading — Basic" }
            TopNav { label: "Product navigation", heading: rsx! {
                TopNavHeading { heading: "Acme Platform", heading_href: "/", logo: rsx! {
                    NavIcon { icon: rsx! { Icon { icon: rsx! {
                        // Neutral's viewColumns glyph uses Lucide Columns.
                        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                            rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
                            path { d: "M12 3v18" }
                        }
                    } } } }
                } }
            } }
            h3 { "Showcase" }
            VStack { gap: SpacingStep::Four,
                TopNav { label: "Plain heading example", heading: rsx! {
                    TopNavHeading { heading: "Acme Platform", logo: rsx! { NavIcon { icon: rsx! { AppIcon {} } } } }
                } }
                TopNav { label: "Linked heading example", heading: rsx! {
                    TopNavHeading { heading: "Acme Platform", heading_href: "/", logo: rsx! { AppIcon {} } }
                } }
            }
            h3 { "Suite, product, and account links" }
            TopNav { id: "top-nav-heading-crowded", label: "Workspace navigation", style: "max-inline-size:18rem",
                heading: rsx! {
                    TopNavHeading {
                        logo: rsx! { AppIcon {} }, logo_label: "Acme Platform home",
                        superheading: "Acme Workspace Suite", superheading_href: "#top-nav-workspace-suite",
                        heading: "Acme Platform", heading_href: "#top-nav-heading-examples",
                        subheading: "Production Account", subheading_href: "#top-nav-production-account",
                        header_end_content: rsx! { Badge { label: "Beta" } },
                    }
                },
                start_content: rsx! {
                    TopNavItem { label: "Workspace", href: "#top-nav-workspace-suite" }
                    TopNavItem { label: "Account settings", href: "#top-nav-production-account" }
                },
            }
            p { id: "top-nav-workspace-suite", "Acme Workspace Suite" }
            p { id: "top-nav-production-account", "Production Account" }
            h3 { "Product menus" }
            TopNav { label: "Product switcher example", heading: rsx! {
                TopNavHeading { id: "top-nav-heading-whole-menu",
                    heading: "Acme Console", superheading: "Acme Suite", subheading: "Production",
                    logo: rsx! { NavIcon { icon: rsx! { AppIcon {} } } },
                    header_end_content: rsx! { Badge { label: "Beta" } },
                    menu: rsx! {
                        NavHeadingMenuItem { label: rsx! { "Workspace suite" }, href: "#top-nav-workspace-suite" }
                        NavHeadingMenuItem { label: rsx! { "Production account" }, href: "#top-nav-production-account" }
                    },
                }
            } }
            TopNav { label: "Linked product switcher example", heading: rsx! {
                TopNavHeading { id: "top-nav-heading-linked-menu",
                    logo: rsx! { AppIcon {} }, logo_label: "Acme product home",
                    heading: "Acme Platform", heading_href: "#top-nav-heading-crowded",
                    superheading: "Suite", superheading_href: "#top-nav-workspace-suite",
                    subheading: "Account", subheading_href: "#top-nav-production-account",
                    menu: rsx! {
                        NavHeadingMenuItem { label: rsx! { "Workspace suite" }, href: "#top-nav-workspace-suite" }
                    },
                }
            } }
            h3 { "Logo link" }
            TopNavHeading { id: "top-nav-logo-only", logo: rsx! { AppIcon {} }, logo_label: "Acme home", heading_href: "#top-nav-heading-examples", style: "width:max-content" }
            h3 { "Narrow heading" }
            TopNavHeading { id: "top-nav-narrow", style: "width:160px", dir: "rtl",
                heading: "Acme Platform product and account", heading_href: "#top-nav-heading-examples",
                subheading_href: "#unused-account",
                logo: rsx! { AppIcon {} }, header_end_content: rsx! {
                    button { r#type: "button", onclick: move |_| settings_activations += 1, "Settings" }
                },
            }
            output { id: "top-nav-settings-activations", "{settings_activations}" }
            TopNavHeading { id: "top-nav-narrow-links", style: "width:160px",
                heading: "Acme Platform product account", heading_href: "#top-nav-heading-examples", superheading: "Choose a workspace", superheading_href: "#top-nav-heading-examples",
                logo: rsx! { AppIcon {} },
            }
        }
    }
}
