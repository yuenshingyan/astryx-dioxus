use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, ElementSize, Icon, LayoutHeader,
    SpacingStep, StatusDot, StatusDotVariant, Tab, TabList, TabMenu, TabMenuOption,
};

use crate::toast_pattern::{DemoToastViewport, use_demo_toasts};

#[component]
pub(super) fn TabListExamples() -> Element {
    rsx! {
        section { id: "tab-list-examples",
            h2 { "Tab List" }
            TabListShowcase {}
            h3 { "TabList — Fill Layout" }
            TabListTabsFillLayout {}
            h3 { "TabList — With Actions" }
            TabListTabsWithActions {}
            h3 { "TabList — With Badge" }
            TabListTabsWithBadge {}
            h3 { "TabList — With Icons" }
            TabListTabsWithIcons {}
            h3 { "TabList — With Overflow Menu" }
            TabListTabsWithMenu {}
            h3 { "TabList — With Status Dot" }
            TabListTabsWithStatusDot {}
            h3 { "Full bleed and overflow modes" }
            TabListGeometryExamples {}
            TabListControlledProbe {}
        }
    }
}

#[component]
fn TabListShowcase() -> Element {
    let mut value = use_signal(|| "home".to_owned());
    rsx! {
        div { id: "tab-list-basic", style: "background: var(--color-background-surface);",
            TabList { label: "Workspace sections", value: value(), on_change: move |next| value.set(next),
                Tab { value: "home", label: "Home" }
                Tab { value: "projects", label: "Projects" }
                Tab { value: "settings", label: "Settings" }
            }
        }
    }
}

#[component]
fn TabListTabsFillLayout() -> Element {
    let mut value = use_signal(|| "home".to_owned());
    rsx! {
        div { style: "inline-size: 500px; max-inline-size: 100%;",
            TabList { label: "Fill layout", value: value(), on_change: move |next| value.set(next), layout: "fill", has_divider: true,
                Tab { value: "home", label: "Home" }
                Tab { value: "projects", label: "Projects" }
                Tab { value: "settings", label: "Settings" }
            }
        }
    }
}

fn action_icon(path: &'static str) -> Element {
    rsx! {
        Icon { icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                path { d: path, stroke_linecap: "round", stroke_linejoin: "round" }
            }
        } }
    }
}

#[component]
fn TabListTabsWithActions() -> Element {
    let mut value = use_signal(|| "all".to_owned());
    let toasts = use_demo_toasts();
    rsx! {
        TabList { label: "Items", value: value(), on_change: move |next| value.set(next), size: ElementSize::Large, has_divider: true,
            Tab { value: "all", label: "All items" }
            Tab { value: "active", label: "Active" }
            Tab { value: "archived", label: "Archived" }
            div { style: "margin-inline-start: auto; display: flex; align-items: center; gap: var(--spacing-1);",
                Button { label: "Filter", variant: ButtonVariant::Ghost, size: ButtonSize::Large, is_icon_only: true,
                    icon: action_icon("M3 4h18l-7 8v6l-4 2v-8Z"),
                    onclick: move |_| toasts.show("Demo: filters would open here"),
                }
                Button { label: "New item", variant: ButtonVariant::Primary, size: ButtonSize::Large,
                    icon: action_icon("M12 4.5v15m7.5-7.5h-15"),
                    onclick: move |_| toasts.show("Demo: a new item form would open here"),
                }
            }
        }
        DemoToastViewport { toasts, label: "Item notifications", dismiss_label: "Dismiss" }
    }
}

#[component]
fn TabListTabsWithBadge() -> Element {
    let mut value = use_signal(|| "inbox".to_owned());
    rsx! {
        TabList { label: "Mail folders", value: value(), on_change: move |next| value.set(next),
            Tab { value: "inbox", label: "Inbox", end_content: rsx! { Badge { variant: BadgeVariant::ERROR, label: "5" } } }
            Tab { value: "sent", label: "Sent" }
            Tab { value: "drafts", label: "Drafts", end_content: rsx! { Badge { variant: BadgeVariant::NEUTRAL, label: "2" } } }
        }
    }
}

#[component]
fn TabListTabsWithIcons() -> Element {
    let mut value = use_signal(|| "home".to_owned());
    rsx! {
        TabList { label: "Icon tabs", value: value(), on_change: move |next| value.set(next),
            Tab { value: "home", label: "Home", icon: rsx! {
                svg { view_box: "0 0 16 16", width: "1em", height: "1em", fill: "currentColor",
                    path { d: "M8.543 2.232a.75.75 0 0 0-1.085 0l-5.25 5.5A.75.75 0 0 0 2.75 9H4v4a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1v-2h1v2a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1V9h1.25a.75.75 0 0 0 .543-1.268l-5.25-5.5Z" }
                }
            } }
            Tab { value: "settings", label: "Settings", icon: rsx! {
                svg { view_box: "0 0 16 16", width: "1em", height: "1em", fill: "currentColor",
                    path { fill_rule: "evenodd",
                        d: "M6.955 1.45A.5.5 0 0 1 7.452 1h1.096a.5.5 0 0 1 .497.45l.17 1.699c.484.12.94.312 1.356.562l1.321-.816a.5.5 0 0 1 .67.087l.774.774a.5.5 0 0 1 .087.67l-.816 1.321c.25.416.442.872.562 1.356l1.699.17a.5.5 0 0 1 .45.497v1.096a.5.5 0 0 1-.45.497l-1.699.17a5.287 5.287 0 0 1-.562 1.356l.816 1.321a.5.5 0 0 1-.087.67l-.774.774a.5.5 0 0 1-.67.087l-1.321-.816a5.287 5.287 0 0 1-1.356.562l-.17 1.699a.5.5 0 0 1-.497.45H7.452a.5.5 0 0 1-.497-.45l-.17-1.699a5.287 5.287 0 0 1-1.356-.562l-1.321.816a.5.5 0 0 1-.67-.087l-.774-.774a.5.5 0 0 1-.087-.67l.816-1.321a5.287 5.287 0 0 1-.562-1.356l-1.699-.17A.5.5 0 0 1 1 8.548V7.452a.5.5 0 0 1 .45-.497l1.699-.17c.12-.484.312-.94.562-1.356L2.895 4.108a.5.5 0 0 1 .087-.67l.774-.774a.5.5 0 0 1 .67-.087l1.321.816a5.287 5.287 0 0 1 1.356-.562l.17-1.699ZM8 10.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z" }
                }
            } }
        }
    }
}

#[component]
fn TabListTabsWithMenu() -> Element {
    let mut value = use_signal(|| "home".to_owned());
    let options = [
        ("analytics", "Analytics"),
        ("reports", "Reports"),
        ("billing", "Billing"),
    ]
    .into_iter()
    .map(|(value, label)| TabMenuOption {
        value: value.into(),
        label: label.into(),
        icon: None,
    })
    .collect();
    rsx! {
        TabList { label: "Workspace with overflow menu", value: value(), on_change: move |next| value.set(next),
            Tab { value: "home", label: "Home" }
            Tab { value: "projects", label: "Projects" }
            TabMenu { label: "More", options }
        }
    }
}

#[component]
fn TabListTabsWithStatusDot() -> Element {
    let mut value = use_signal(|| "production".to_owned());
    rsx! {
        TabList { label: "Environments", value: value(), on_change: move |next| value.set(next),
            Tab { value: "production", label: "Production", end_content: rsx! { StatusDot { variant: StatusDotVariant::SUCCESS, label: "Healthy" } } }
            Tab { value: "staging", label: "Staging", end_content: rsx! { StatusDot { variant: StatusDotVariant::WARNING, label: "Degraded" } } }
            Tab { value: "development", label: "Development" }
        }
    }
}

#[component]
fn TabListGeometryExamples() -> Element {
    let mut value = use_signal(|| "home".to_owned());
    let mut is_scrollable = use_signal(|| false);
    let overflow = if is_scrollable() { "scroll" } else { "visible" };
    rsx! {
        LayoutHeader { id: "tab-list-bleed", padding: SpacingStep::Six,
            div { "Workspace" }
            div {
                TabList { label: "Full-bleed layout", value: value(), on_change: move |next| value.set(next),
                    size: ElementSize::Small, layout: "fill", has_divider: true, is_full_bleed: true,
                    Tab { value: "home", label: "Home" }
                    Tab { value: "projects", label: "Projects" }
                }
            }
        }
        button { id: "tab-list-toggle-scroll", r#type: "button", onclick: move |_| is_scrollable.toggle(),
            if is_scrollable() { "Show overflow" } else { "Enable scrolling" }
        }
        div { id: "tab-list-overflow-modes", style: "inline-size: 16rem; max-inline-size: 100%;",
            TabList { label: "Overflow modes", value: value(), on_change: move |next| value.set(next),
                overflow,
                Tab { value: "home", label: "Home" }
                Tab { value: "milestones", label: "Milestones" }
                Tab { value: "contributors", label: "Contributors" }
                Tab { value: "projects", label: "Project settings" }
            }
        }
    }
}

#[component]
fn TabListControlledProbe() -> Element {
    let mut value = use_signal(|| "first".to_owned());
    let mut requested = use_signal(String::new);
    let mut count = use_signal(|| 0);
    rsx! {
        div { id: "tab-list-controlled-probe",
            output { id: "tab-list-requested", "{requested}" }
            output { id: "tab-list-request-count", "{count}" }
            button { id: "tab-list-select-last", r#type: "button",
                onclick: move |_| value.set("last".to_owned()), "Select last externally"
            }
            div { style: "inline-size: 16rem; max-inline-size: 100%;",
                TabList { label: "Controlled selection probe", value: value(),
                    on_change: move |next| {
                        requested.set(next);
                        count += 1;
                    },
                    Tab { value: "first", label: "First section" }
                    Tab { value: "middle", label: "Middle section" }
                    Tab { value: "last", label: "Last section" }
                }
            }
        }
    }
}
