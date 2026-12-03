use dioxus::prelude::*;

use astryx_dioxus::{ElementSize, NavHeadingMenu, NavHeadingMenuItem, SideNav, SideNavHeading};

#[component]
pub(super) fn NavHeadingMenuShowcase() -> Element {
    let mut selection_count = use_signal(|| 0);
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
            div { id: "nav-heading-menu-size-matrix",
                NavHeadingMenu { id: "heading-menu-size-sm", size: ElementSize::Small,
                    "aria-label": "Small products",
                    NavHeadingMenuItem { label: rsx! { "Small row" } }
                }
                NavHeadingMenu { id: "heading-menu-size-md", "aria-label": "Medium products",
                    NavHeadingMenuItem { label: rsx! { "Medium row" } }
                }
                NavHeadingMenu { id: "heading-menu-size-lg", size: ElementSize::Large,
                    "aria-label": "Large products",
                    NavHeadingMenuItem { label: rsx! { "Large row" } }
                }
                NavHeadingMenu { id: "heading-menu-size-override", size: ElementSize::Large,
                    min_width: Some("calc(100px + 23px)".into()), style: "min-width:999px",
                    "aria-label": "Custom products", tabindex: -1,
                    NavHeadingMenuItem { id: "heading-menu-closure-action", label: rsx! { "Activate" },
                        on_select: move |_| selection_count += 1,
                    }
                    div { role: "separator" }
                    span { "Custom content" }
                    NavHeadingMenuItem { id: "heading-menu-closure-disabled", label: rsx! { "Unavailable" },
                        is_disabled: true, on_select: move |_| selection_count += 100,
                    }
                }
                output { id: "heading-menu-closure-count", "{selection_count}" }
            }
            // Local fragment destinations keep the example self-contained.
            p { id: "nav-heading-menu-dashboard", "Dashboard" }
            p { id: "nav-heading-menu-analytics", "Analytics" }
            p { id: "nav-heading-menu-settings", "Settings" }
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
