use dioxus::prelude::*;

use astryx_dioxus::{
    AppShellMobileProvider, AppShellMobileState, HStack, Icon, MobileNav, MobileNavToggle,
    SideNavItem, SideNavSection, SpacingStep, StackCrossAlignment, Text, TextWeight,
};

#[component]
fn ToggleDrawer(id: &'static str, children: Element) -> Element {
    let mut is_open = use_signal(|| false);
    let toggle_mobile_nav = use_callback(move |()| is_open.toggle());
    let state = AppShellMobileState {
        is_mobile: true,
        is_mobile_nav_enabled: true,
        is_mobile_nav_open: is_open(),
        mobile_nav_id: Some(id.into()),
        toggle_mobile_nav: Some(toggle_mobile_nav),
    };
    rsx! {
        AppShellMobileProvider { state,
            HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                {children}
                Text { weight: TextWeight::Bold, "Page title" }
            }
            MobileNav { header_text: "Navigation",
                SideNavSection { title: "Pages",
                    SideNavItem { label: "Home", href: "#mobile-nav-toggle-examples", is_selected: true }
                    SideNavItem { label: "Settings", href: "#mobile-nav-toggle-examples" }
                }
            }
        }
    }
}

#[component]
fn MobileNavToggleBasic() -> Element {
    rsx! {
        h3 { "MobileNavToggle — Basic" }
        ToggleDrawer { id: "mobile-nav-basic-panel",
            MobileNavToggle { label: "Open menu",
                Icon { icon: "viewColumns", class: "custom-toggle-icon" }
            }
        }
    }
}

#[component]
fn MobileNavToggleShowcase() -> Element {
    rsx! {
        h3 { "MobileNavToggle" }
        ToggleDrawer { id: "mobile-nav-showcase-panel", MobileNavToggle {} }
    }
}

#[component]
pub(super) fn MobileNavToggleExamples() -> Element {
    rsx! {
        section { id: "mobile-nav-toggle-examples", "data-astryx-theme": "neutral",
            h2 { "Mobile Nav Toggle examples" }
            MobileNavToggleBasic {}
            MobileNavToggleShowcase {}
        }
    }
}
