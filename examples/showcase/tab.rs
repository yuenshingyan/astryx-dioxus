use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, ElementSize, Icon, IconSize, StatusDot, StatusDotVariant, Tab, TabList,
    TabListMode, TabMode, Theme, ThemeName, TooltipProps,
};

#[component]
pub(super) fn TabExamples() -> Element {
    let mut panel = use_signal(|| "overview".to_owned());
    let mut section = use_signal(|| "summary".to_owned());
    rsx! {
        section { id: "tab-examples",
            h2 { "Tab" }
            TabShowcase {}
            TabWithSelectedIcon {}
            h3 { "Scrolling tabs" }
            div { id: "overflow-tabs", dir: "ltr", style: "inline-size: 16rem; max-inline-size: 100%;",
                TabList { label: "Project sections", value: section(), has_divider: true, on_change: move |value| section.set(value),
                    Tab { value: "summary", label: "Summary" }
                    Tab { value: "milestones", label: "Milestones" }
                    Tab { value: "contributors", label: "Contributors" }
                    Tab { value: "resources", label: "Resources" }
                    Tab { value: "settings", label: "Project settings" }
                }
            }
            h3 { "Panel tabs" }
            div { dir: "rtl",
                TabList { label: "Project views", mode: TabListMode::Panels, value: panel(), has_divider: true, on_change: move |value| panel.set(value),
                    Tab { id: "overview-tab", value: "overview", label: "Overview", mode: TabMode::Panel { panel_id: "overview-panel".into() } }
                    Tab { value: "draft", label: "Draft", is_disabled: true }
                    Tab { id: "activity-tab", value: "activity", label: "Activity", mode: TabMode::Panel { panel_id: "activity-panel".into() } }
                }
                div { id: "overview-panel", role: "tabpanel", "aria-labelledby": "overview-tab", hidden: panel() != "overview", "Project overview" }
                div { id: "activity-panel", role: "tabpanel", "aria-labelledby": "activity-tab", hidden: panel() != "activity", "Recent activity" }
            }
            EditorTabs {}
            SettingsTabs {}
            NavigationDiagnostic {}
        }
    }
}

// Intentional invalid association exercises the documented development warning.
#[component]
fn NavigationDiagnostic() -> Element {
    let mut value = use_signal(|| "named".to_owned());
    rsx! {
        div { id: "tab-navigation-diagnostic", "data-development": cfg!(debug_assertions).to_string(),
            h3 { "Navigation ignores panel IDs (development diagnostic)" }
            TabList { label: "Navigation diagnostic", value: value(), overflow: "visible",
                on_change: move |next| value.set(next),
                Tab { value: "named", label: "Named action", panel_id: "not-a-navigation-panel" }
                Tab { value: "hidden", label: "Hidden action", is_label_hidden: true,
                    icon: rsx! { Icon { icon: "check" } },
                }
            }
        }
    }
}

#[component]
fn TabShowcase() -> Element {
    let mut value = use_signal(|| "inbox".to_owned());
    rsx! {
        TabList { label: "Mail folders", value: value(), on_change: move |next| value.set(next),
            Tab { value: "inbox", label: "Inbox", end_content: rsx! { Badge { label: "3", variant: BadgeVariant::INFO } } }
            Tab { value: "archive", label: "Archive", icon: rsx! { Icon { icon: "check", size: IconSize::Medium } },
                end_content: rsx! { StatusDot { label: "Synced", variant: StatusDotVariant::SUCCESS } },
            }
            Tab { value: "drafts", label: "Drafts", is_disabled: true }
        }
    }
}

#[component]
fn TabWithSelectedIcon() -> Element {
    let mut value = use_signal(|| "favorites".to_owned());
    rsx! {
        div { id: "tab-with-selected-icon",
            h3 { "Tab — Selected Icon" }
            TabList { label: "Saved views", value: value(), on_change: move |next| value.set(next),
                Tab { value: "favorites", label: "Favorites", icon: star_icon(false), selected_icon: star_icon(true) }
                Tab { value: "recent", label: "Recent" }
            }
        }
    }
}

fn star_icon(is_filled: bool) -> Element {
    rsx! {
        Icon { size: IconSize::Medium, icon: rsx! {
            svg { view_box: "0 0 16 16", width: "100%", height: "100%",
                fill: if is_filled { "currentColor" } else { "none" },
                stroke: if is_filled { "none" } else { "currentColor" },
                path { d: "m8 1.5 2 4.1 4.5.7-3.3 3.2.8 4.5-4-2.1L4 14l.8-4.5-3.3-3.2 4.5-.7L8 1.5Z" }
            }
        } }
    }
}

#[component]
fn EditorTabs() -> Element {
    let mut value = use_signal(|| "app".to_owned());
    let theme = ThemeName::new("full-width-tab-indicator")?;
    rsx! {
        div { id: "tab-editor-example",
            h3 { "Underline the whole tab in one strip" }
            Theme { theme,
                TabList { label: "Open files", value: value(), on_change: move |next| value.set(next),
                    size: ElementSize::Small, has_divider: true,
                    Tab { value: "app", label: "App.tsx" }
                    Tab { value: "styles", label: "styles.css" }
                }
            }
        }
    }
}

#[component]
fn SettingsTabs() -> Element {
    let mut value = use_signal(|| "general".to_owned());
    let tooltip = TooltipProps::use_tooltip(TooltipProps::options());
    let general_tab_id = tooltip.trigger_id.clone();
    rsx! {
        div { id: "tab-help-example",
            h3 { "Describe a tab with help text" }
            TabList { label: "Settings", role: "tablist", value: value(), on_change: move |next| value.set(next),
                Tab { id: general_tab_id.clone(), value: "general", label: "General", panel_id: "panel-general",
                    end_content: rsx! { Icon { icon: "info", size: IconSize::Small } },
                }
                Tab { id: "advanced-settings-tab", value: "advanced", label: "Advanced", panel_id: "panel-advanced" }
            }
            {tooltip.render_tooltip(rsx! { "Name, language, and time zone for this workspace." })}
            div { id: "panel-general", role: "tabpanel", "aria-labelledby": general_tab_id, hidden: value() != "general", "General settings" }
            div { id: "panel-advanced", role: "tabpanel", "aria-labelledby": "advanced-settings-tab", hidden: value() != "advanced", "Advanced settings" }
        }
    }
}
