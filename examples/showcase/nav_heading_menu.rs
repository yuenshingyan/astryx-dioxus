use dioxus::prelude::*;

use astryx_dioxus::{
    ElementSize, NavHeadingMenu, NavHeadingMenuItem, SideNav, SideNavHeading, SizeValue,
};

#[component]
pub(super) fn NavHeadingMenuShowcase() -> Element {
    let mut selection = use_signal(|| "No action selected".to_owned());
    rsx! {
        section { id: "nav-heading-menu-examples", "data-astryx-theme": "neutral",
            h2 { "NavHeadingMenu" }
            div { style: "height:100px",
                SideNav { label: "Product navigation",
                    header: rsx! {
                        SideNavHeading { id: "nav-heading-menu-switcher", heading: "Acme Platform",
                            icon: rsx! { AppIcon {} },
                            menu: rsx! {
                                NavHeadingMenu { id: "nav-heading-menu-destinations", "aria-label": "Products",
                                    size: ElementSize::Large, tabindex: -1,
                                    NavHeadingMenuItem { label: rsx! { "Dashboard" }, href: "#nav-heading-menu-dashboard" }
                                    NavHeadingMenuItem { label: rsx! { "Analytics" }, href: "#nav-heading-menu-analytics" }
                                    NavHeadingMenuItem { label: rsx! { "Settings" }, href: "#nav-heading-menu-settings" }
                                }
                            },
                        }
                    },
                    children: VNode::empty(),
                }
            }
            // Local fragment destinations keep the example self-contained.
            p { id: "nav-heading-menu-dashboard", "Dashboard" }
            p { id: "nav-heading-menu-analytics", "Analytics" }
            p { id: "nav-heading-menu-settings", "Settings" }
            p { role: "status", "{selection}" }
            div { style: "display:flex;flex-wrap:wrap;gap:24px;align-items:start",
                for (name, size) in [
                    ("Small actions", ElementSize::Small),
                    ("Medium actions", ElementSize::Medium),
                    ("Large actions", ElementSize::Large),
                ] {
                    div {
                        h3 { "{name}" }
                        NavHeadingMenu {
                            size, "aria-label": name,
                            NavHeadingMenuItem {
                                label: rsx! { "Account" },
                                on_select: move |_| selection.set("Account selected".to_owned()),
                            }
                            NavHeadingMenuItem {
                                label: rsx! { "Appearance" },
                                on_select: move |_| selection.set("Appearance selected".to_owned()),
                            }
                            NavHeadingMenuItem {
                                label: rsx! { "Archived products" }, is_disabled: true,
                            }
                            div {
                                role: "menuitem", tabindex: -1,
                                style: "padding:8px;border-radius:var(--radius-element);cursor:pointer",
                                onclick: move |_| selection.set("Custom action selected".to_owned()),
                                "Custom action"
                            }
                        }
                    }
                }
            }
            h3 { "Scrolling actions" }
            NavHeadingMenu {
                "aria-label": "More products", min_width: SizeValue::Pixels(240.0),
                style: "max-height:160px",
                p { style: "padding:8px;margin:0", "Drag through actions, or select this descriptive text." }
                for name in ["Accounts", "Analytics", "Billing", "Calendar", "Dashboard", "Documents", "Projects", "Settings"] {
                    NavHeadingMenuItem {
                        label: rsx! { "{name}" },
                        on_select: move |_| selection.set(format!("{name} selected")),
                    }
                }
            }
        }
    }
}

#[component]
fn AppIcon() -> Element {
    rsx! {
        svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
            path { stroke_linecap: "round", stroke_linejoin: "round",
                d: "M3.75 6A2.25 2.25 0 0 1 6 3.75h2.25A2.25 2.25 0 0 1 10.5 6v2.25a2.25 2.25 0 0 1-2.25 2.25H6a2.25 2.25 0 0 1-2.25-2.25V6ZM3.75 15.75A2.25 2.25 0 0 1 6 13.5h2.25a2.25 2.25 0 0 1 2.25 2.25V18a2.25 2.25 0 0 1-2.25 2.25H6A2.25 2.25 0 0 1 3.75 18v-2.25ZM13.5 6a2.25 2.25 0 0 1 2.25-2.25H18A2.25 2.25 0 0 1 20.25 6v2.25A2.25 2.25 0 0 1 18 10.5h-2.25a2.25 2.25 0 0 1-2.25-2.25V6ZM13.5 15.75a2.25 2.25 0 0 1 2.25-2.25H18a2.25 2.25 0 0 1 2.25 2.25V18A2.25 2.25 0 0 1 18 20.25h-2.25A2.25 2.25 0 0 1 13.5 18v-2.25Z",
            }
        }
    }
}
