use dioxus::prelude::*;

use astryx_dioxus::{
    SideNav, SideNavCollapseButton, SideNavControlledCollapsible, SideNavHeading, SideNavItem,
    SideNavSection,
};

// Keep this collapsed presentation local until SideNav owns rail collapse.
const DEMO_CSS: &str = r"
  #side-nav-collapse-button-examples .collapse-demo-rail {
    block-size: 12rem;
    background: var(--color-background-surface);
  }
  #side-nav-collapse-button-examples .collapse-demo-rail[data-demo-collapsed] {
    inline-size: var(--spacing-12);
  }
  #side-nav-collapse-button-examples [data-demo-collapsed] .astryx-side-nav__bottom {
    align-items: center;
    padding-block-start: 0;
  }
  #side-nav-collapse-button-examples [data-demo-collapsed] .astryx-side-nav-item {
    justify-content: center;
    padding-inline: 0;
  }
  #side-nav-collapse-button-examples [data-demo-collapsed] .astryx-side-nav-item__label {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    clip-path: inset(50%);
  }
";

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
    };
    let items = rsx! {
        SideNavItem { label: "Home", icon: item_icon(HOME_PATH), is_selected: true, href: "#side-nav-collapse-button-examples" }
        SideNavItem { label: "Projects", icon: item_icon(FOLDER_PATH), href: "#side-nav-collapse-button-examples" }
    };
    let header = (has_heading && !is_collapsed()).then(|| {
        rsx! {
            SideNavHeading { heading: "Workspace" }
        }
    });
    rsx! {
        SideNav {
            label: if has_heading { "Workspace navigation" } else { "Basic navigation" },
            class: "collapse-demo-rail",
            "data-demo-collapsed": is_collapsed().then_some("true"),
            header,
            footer_icons: rsx! {
                SideNavCollapseButton { collapsible: config,
                    id: if has_heading { "collapse-workspace" } else { "collapse-basic" },
                    onclick: move |event: MouseEvent| { if should_cancel() { event.prevent_default(); } },
                }
            },
            if has_heading {
                SideNavSection { title: "Main", is_header_hidden: is_collapsed(), {items} }
            } else { {items} }
        }
        if has_heading {
            button { id: "collapse-cancel", r#type: "button", onclick: move |_| should_cancel.toggle(), "Cancel toggle while enabled" }
        }
    }
}

#[component]
pub(super) fn SideNavCollapseButtonExamples() -> Element {
    rsx! {
        section { id: "side-nav-collapse-button-examples", "data-astryx-theme": "neutral",
            style { {DEMO_CSS} }
            h2 { "SideNavCollapseButton" }
            h3 { "SideNavCollapseButton — Basic" }
            Rail {}
            h3 { "Side Nav Collapse Button" }
            Rail { has_heading: true }
        }
    }
}
