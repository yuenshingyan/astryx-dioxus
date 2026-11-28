use dioxus::events::onmounted;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;

use astryx_dioxus::{
    HStack, Icon, NavIcon, SideNavHeading, SpacingStep, StackCrossAlignment, TopNavHeading,
};

#[component]
fn Glyph(children: Element) -> Element {
    // Neutral's semantic Icon mapping uses Lucide. See THIRD_PARTY_NOTICES.md.
    rsx! {
        svg { view_box: "0 0 24 24", width: "1em", height: "1em", fill: "none", stroke: "currentColor",
            stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", {children}
        }
    }
}

#[component]
fn Marks(id: &'static str, #[props(default)] has_wrench: bool) -> Element {
    rsx! {
        HStack { id, gap: SpacingStep::Four, v_align: StackCrossAlignment::Center,
            NavIcon { icon: rsx! { Icon { icon: rsx! { Glyph {
                path { d: "m21 21-4.34-4.34" }
                circle { cx: "11", cy: "11", r: "8" }
            } } } } }
            NavIcon { icon: rsx! { Icon { icon: rsx! { Glyph {
                path { d: "M8 2v3" }
                path { d: "M16 2v3" }
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                path { d: "M3 9h18" }
            } } } } }
            if has_wrench {
                NavIcon { icon: rsx! { Icon { icon: rsx! { Glyph {
                    path { d: "M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.106-3.105c.32-.322.863-.22.983.218a6 6 0 0 1-8.259 7.057l-7.91 7.91a1 1 0 0 1-2.999-3l7.91-7.91a6 6 0 0 1 7.057-8.259c.438.12.54.662.219.984z" }
                } } } } }
            }
        }
    }
}

fn is_mounted_nav_icon(event: &MountedEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    if let Some(element) = event.data().downcast::<WebElement>() {
        return element.tag_name() == "SPAN" && element.id() == "nav-icon-restyled";
    }
    let _ = event;
    false
}

#[component]
fn HostExamples() -> Element {
    let mut mounts = use_signal(|| 0);
    rsx! {
        div { id: "nav-icon-hosts",
            h3 { "Navigation heading composition" }
            style { "#nav-icon-hosts .custom-mark {{ width: 36px; }} #nav-icon-hosts .raw-mark {{ border-radius: 25%; }}" }
            nav { "aria-label": "NavIcon link examples",
                SideNavHeading { id: "nav-icon-workspace", heading: "Workspace", heading_href: "#nav-icon-example-destination",
                    "aria-current": "page", icon: rsx! {
                        NavIcon { id: "nav-icon-restyled", class: "custom-mark", style: "width:40px;height:40px", "data-mounts": mounts(),
                            attributes: vec![
                                Attribute::new("class", "raw-mark", None, false),
                                Attribute::new("style", "width:44px", None, false),
                                onmounted(move |event| { if is_mounted_nav_icon(&event) { mounts += 1; } }),
                            ],
                            icon: rsx! { Icon { icon: rsx! { Glyph { path { d: "M8 12h8" } } } } },
                        }
                    },
                }
                TopNavHeading { id: "nav-icon-home", heading_href: "#nav-icon-example-destination",
                    logo: rsx! {
                        NavIcon { icon: rsx! { Icon { label: "Workspace home", icon: rsx! { Glyph { path { d: "M4 11l8-7 8 7v9H4z" } } } } } }
                    },
                }
            }
            p { id: "nav-icon-example-destination", "Workspace example destination" }
        }
    }
}

#[component]
pub(super) fn NavIconExamples() -> Element {
    rsx! {
        section { id: "nav-icon-examples", "data-astryx-theme": "neutral",
            h2 { "Nav Icon" }
            h3 { "NavIcon — Basic" }
            Marks { id: "nav-icon-basic" }
            h3 { "NavIcon" }
            Marks { id: "nav-icon-showcase", has_wrench: true }
            HostExamples {}
        }
    }
}
