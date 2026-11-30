use dioxus::prelude::*;

use astryx_dioxus::{
    SideNav, SideNavCollapseButton, SideNavControlledCollapsible, SideNavHeading, SideNavItem,
    SideNavSection,
};

const RAIL_STYLE: &str = "block-size: 12rem; background: var(--color-background-surface);";

const HOME_PATH: &str = "m2.25 12 8.954-8.955c.44-.439 1.152-.439 1.591 0L21.75 12M4.5 9.75v10.125c0 .621.504 1.125 1.125 1.125H9.75v-4.875c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125V21h4.125c.621 0 1.125-.504 1.125-1.125V9.75M8.25 21h8.25";
const FOLDER_PATH: &str = "M2.25 12.75V12A2.25 2.25 0 0 1 4.5 9.75h15A2.25 2.25 0 0 1 21.75 12v.75m-8.69-6.44-2.12-2.12a1.5 1.5 0 0 0-1.061-.44H4.5A2.25 2.25 0 0 0 2.25 6v12a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18V9a2.25 2.25 0 0 0-2.25-2.25h-5.379a1.5 1.5 0 0 1-1.06-.44Z";

fn item_icon(path_data: &str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", width: "1rem", height: "1rem", fill: "none", stroke: "currentColor", stroke_width: "1.5",
            path { d: path_data, stroke_linecap: "round", stroke_linejoin: "round" }
        }
    }
}

#[component]
fn Rail(#[props(default)] has_heading: bool) -> Element {
    let mut is_collapsed = use_signal(|| false);
    let mut should_cancel = use_signal(|| false);
    let config = SideNavControlledCollapsible {
        is_collapsed: is_collapsed(),
        on_collapsed_change: EventHandler::new(move |next| is_collapsed.set(next)),
    }
    .with_options(|config| config.has_button = Some(false));
    let items = rsx! {
        SideNavItem { label: "Home", icon: item_icon(HOME_PATH), is_selected: true, href: "#side-nav-collapse-button-examples" }
        SideNavItem { label: "Projects", icon: item_icon(FOLDER_PATH), href: "#side-nav-collapse-button-examples" }
    };
    let header = has_heading.then(|| {
        rsx! {
            SideNavHeading { heading: "Workspace" }
        }
    });
    rsx! {
        SideNav {
            label: if has_heading { "Workspace navigation" } else { "Basic navigation" },
            style: RAIL_STYLE,
            header,
            collapsible: config,
            footer_icons: rsx! {
                SideNavCollapseButton {
                    id: if has_heading { "collapse-workspace" } else { "collapse-basic" },
                    onclick: move |event: MouseEvent| { if should_cancel() { event.prevent_default(); } },
                }
            },
            if has_heading {
                SideNavSection { title: "Main", {items} }
            } else { {items} }
        }
        if has_heading {
            button { id: "collapse-cancel", r#type: "button", "aria-pressed": should_cancel().to_string(),
                onclick: move |_| should_cancel.toggle(), "Cancel toggle while enabled" }
        }
    }
}

#[component]
fn ExternalRail() -> Element {
    let mut is_collapsed = use_signal(|| false);
    let handle_ref = use_signal(|| None::<SideNavControlledCollapsible>);
    let config = SideNavControlledCollapsible {
        is_collapsed: is_collapsed(),
        on_collapsed_change: EventHandler::new(move |next| is_collapsed.set(next)),
    }
    .with_options(|config| config.button_label = Some("Toggle project navigation".into()));
    rsx! {
        SideNavCollapseButton { id: "collapse-external", collapsible: config.clone() }
        SideNavCollapseButton { id: "collapse-legacy", handle_ref, label: "Toggle via legacy handle" }
        SideNav { id: "collapse-external-rail", label: "Project navigation", style: RAIL_STYLE, collapsible: config, handle_ref,
            SideNavItem { label: "Projects", icon: item_icon(FOLDER_PATH), href: "#side-nav-collapse-button-examples" }
        }
    }
}

#[component]
pub(super) fn SideNavCollapseButtonExamples() -> Element {
    rsx! {
        section { id: "side-nav-collapse-button-examples", "data-astryx-theme": "neutral",
            h2 { "SideNavCollapseButton" }
            h3 { "SideNavCollapseButton — Basic" }
            Rail {}
            h3 { "Side Nav Collapse Button" }
            Rail { has_heading: true }
            h3 { "External controlled toggle" }
            ExternalRail {}
        }
    }
}
