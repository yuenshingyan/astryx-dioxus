use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, HStack, NavHeadingMenuItem, SideNav, SideNavHeading, SideNavItem,
    SpacingStep,
};

#[component]
fn AppIcon() -> Element {
    rsx! {
        svg { width: "24", height: "24", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linejoin: "round", "aria-hidden": "true",
            for (x, y) in [(4, 4), (14, 4), (4, 14), (14, 14)] {
                rect { key: "{x}-{y}", x: "{x}", y: "{y}", width: "6", height: "6", rx: "2" }
            }
        }
    }
}

#[component]
fn ShowcaseAppIcon() -> Element {
    rsx! {
        svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
            path { stroke_linecap: "round", stroke_linejoin: "round",
                d: "M3.75 6A2.25 2.25 0 0 1 6 3.75h2.25A2.25 2.25 0 0 1 10.5 6v2.25a2.25 2.25 0 0 1-2.25 2.25H6a2.25 2.25 0 0 1-2.25-2.25V6ZM3.75 15.75A2.25 2.25 0 0 1 6 13.5h2.25a2.25 2.25 0 0 1 2.25 2.25V18a2.25 2.25 0 0 1-2.25 2.25H6A2.25 2.25 0 0 1 3.75 18v-2.25ZM13.5 6a2.25 2.25 0 0 1 2.25-2.25H18A2.25 2.25 0 0 1 20.25 6v2.25A2.25 2.25 0 0 1 18 10.5h-2.25a2.25 2.25 0 0 1-2.25-2.25V6ZM13.5 15.75a2.25 2.25 0 0 1 2.25-2.25H18a2.25 2.25 0 0 1 2.25 2.25V18A2.25 2.25 0 0 1 18 20.25h-2.25a2.25 2.25 0 0 1-2.25-2.25v-2.25Z",
            }
        }
    }
}

#[component]
pub(super) fn SideNavHeadingExamples() -> Element {
    let mut settings_clicks = use_signal(|| 0);
    let mut manage_clicks = use_signal(|| 0);
    rsx! {
        section { id: "side-nav-heading-examples", "data-astryx-theme": "neutral",
            h2 { "SideNavHeading" }
            h3 { "Basic" }
            SideNav { label: "Analytics navigation", style: "max-width:240px",
                header: rsx! {
                    SideNavHeading { id: "side-nav-heading-basic", heading: "Analytics", heading_href: "/", icon: rsx! { AppIcon {} } }
                },
                SideNavItem { label: "Reports", href: "#side-nav-heading-examples" }
            }
            h3 { "Side Nav Heading" }
            HStack { id: "side-nav-heading-showcase", gap: SpacingStep::Six,
                SideNav { label: "Side navigation with a heading",
                    header: rsx! {
                        SideNavHeading { heading: "Analytics", heading_href: "/", icon: rsx! { ShowcaseAppIcon {} } }
                    },
                    children: VNode::empty(),
                }
                SideNav { label: "Side navigation with a heading, superheading and subheading",
                    header: rsx! {
                        SideNavHeading { heading: "Analytics", heading_href: "/", icon: rsx! { ShowcaseAppIcon {} },
                            superheading: "Acme Corp", subheading: "Production",
                        }
                    },
                    children: VNode::empty(),
                }
            }
            h3 { "Trailing action" }
            SideNavHeading { id: "side-nav-heading-trailing", heading: "Analytics", heading_href: "#side-nav-heading-examples",
                header_end_content: rsx! {
                    button { r#type: "button", onclick: move |_| settings_clicks += 1, "Settings" }
                },
            }
            output { id: "side-nav-heading-settings-count", "{settings_clicks}" }
            h3 { "Product menu" }
            SideNav { id: "side-nav-heading-menu-only-rail", label: "Workspace navigation",
                style: "max-width:280px", collapsible: true,
                header: rsx! {
                    SideNavHeading { id: "side-nav-heading-menu-only", heading: "Workspace", icon: rsx! { AppIcon {} },
                        header_end_content: rsx! { Badge { label: "Beta", variant: BadgeVariant::INFO } },
                        menu: rsx! { NavHeadingMenuItem { label: rsx! { "All workspaces" }, href: "#side-nav-heading-showcase" } },
                    }
                },
                children: VNode::empty(),
            }
            h3 { id: "side-nav-heading-menu-destination", "Links and product menu" }
            SideNav { id: "side-nav-heading-menu-rail", label: "Product navigation",
                style: "max-width:280px", collapsible: true,
                header: rsx! {
                    SideNavHeading { id: "side-nav-heading-mixed", heading: "Analytics", icon: rsx! { AppIcon {} },
                        heading_href: "#side-nav-heading-menu-destination",
                        superheading: "Acme Corp", superheading_href: "#side-nav-heading-showcase",
                        subheading: "Production",
                        header_end_content: rsx! { button { r#type: "button", onclick: move |_| manage_clicks += 1, "Manage" } },
                        menu: rsx! { NavHeadingMenuItem { label: rsx! { "Reports" }, href: "#side-nav-heading-basic" } },
                    }
                },
                children: VNode::empty(),
            }
            output { id: "side-nav-heading-manage-count", "{manage_clicks}" }
        }
    }
}
