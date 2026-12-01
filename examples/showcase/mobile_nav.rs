use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Icon, MobileNav, MobileNavSide, SideNavItem, SideNavSection,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DrawerExample {
    Basic,
    End,
    Showcase,
    WithoutTitle,
}

#[component]
fn NavigationIcon(path: &'static str) -> Element {
    rsx! {
        Icon { icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                stroke_linecap: "round", stroke_linejoin: "round", path { d: path }
            }
        } }
    }
}

#[component]
fn DemoDrawer(example: DrawerExample) -> Element {
    let mut is_open = use_signal(|| false);
    let (id, title) = match example {
        DrawerExample::Basic => ("mobile-nav-preview", Some("Navigation")),
        DrawerExample::End => ("mobile-nav-end", Some("Settings")),
        DrawerExample::Showcase => ("mobile-nav-showcase", Some("Navigation")),
        DrawerExample::WithoutTitle => ("mobile-nav-without-title", None),
    };
    let is_end = example == DrawerExample::End;
    let has_title = title.is_some();
    let has_item_icons = example != DrawerExample::Showcase;
    let icon = |path: &'static str| has_item_icons.then(|| rsx! { NavigationIcon { path } });
    rsx! {
        Button {
            id: format!("open-{id}"), label: if is_end { "Open from Right" } else { "Open Navigation" },
            variant: if is_end { ButtonVariant::Primary } else { ButtonVariant::Ghost },
            icon: (!is_end).then(|| rsx! { NavigationIcon { path: "M4 6h16M4 12h16M4 18h16" } }),
            is_icon_only: !is_end, "aria-controls": id, "aria-haspopup": "dialog", "aria-expanded": is_open().to_string(),
            onclick: move |_| is_open.set(true),
        }
        MobileNav {
            id, is_open: is_open(), on_open_change: move |open| is_open.set(open),
            header_text: title.map(str::to_owned),
            side: if is_end { MobileNavSide::End } else { MobileNavSide::Auto },
            if !is_end {
                SideNavSection { title: "Main",
                    SideNavItem { label: "Dashboard", href: "#mobile-nav-examples", is_selected: true,
                        icon: icon("M3 11l9-8 9 8M5 10v10h14V10M10 20v-6h4v6"),
                    }
                    SideNavItem { label: "Projects", href: "#mobile-nav-examples",
                        icon: icon("M3 6h7l2 2h9v11H3z"),
                    }
                    if has_title {
                        SideNavItem { label: "Analytics", href: "#mobile-nav-examples",
                            icon: icon("M4 4v16h16M9 15v-3m5 3V8m5 7V5"),
                        }
                    }
                }
            }
            if has_title {
                SideNavSection { title: "Settings",
                    SideNavItem { label: "General", href: "#mobile-nav-examples",
                        icon: icon("M4 6h16M4 12h16M4 18h16M8 4v4m8 2v4M8 16v4"),
                    }
                    SideNavItem { label: "Team", href: "#mobile-nav-examples",
                        icon: icon("M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zm-7 9v-2a4 4 0 0 1 4-4h6a4 4 0 0 1 4 4v2z"),
                    }
                }
            }
        }
    }
}

#[component]
fn MobileNavBasicMobileNav() -> Element {
    rsx! {
        h3 { "MobileNav — Basic Drawer" }
        DemoDrawer { example: DrawerExample::Basic }
    }
}

#[component]
fn MobileNavEndSideMobileNav() -> Element {
    rsx! {
        h3 { "MobileNav — End Side Drawer" }
        DemoDrawer { example: DrawerExample::End }
    }
}

#[component]
fn MobileNavShowcase() -> Element {
    rsx! {
        h3 { "MobileNav" }
        DemoDrawer { example: DrawerExample::Showcase }
    }
}

#[component]
fn MobileNavWithoutTitleMobileNav() -> Element {
    rsx! {
        h3 { "MobileNav — Without Title" }
        DemoDrawer { example: DrawerExample::WithoutTitle }
    }
}

#[component]
pub(super) fn MobileNavExamples() -> Element {
    rsx! {
        section { id: "mobile-nav-examples",
            h2 { "MobileNav examples" }
            MobileNavBasicMobileNav {}
            MobileNavEndSideMobileNav {}
            MobileNavShowcase {}
            MobileNavWithoutTitleMobileNav {}
        }
    }
}
