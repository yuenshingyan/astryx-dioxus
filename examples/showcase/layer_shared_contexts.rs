use astryx_dioxus::{
    Avatar, AvatarPixelSize, AvatarSize, AvatarStatusDot, AvatarTooltip, Button,
    LayerContentBoundary, Layout, LayoutContent, LayoutHeader, LayoutHeight, LayoutPanel,
    SizeValue,
};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReporterState {
    Named(&'static str),
    Unnamed,
    Unmounted,
}

#[component]
fn SharedStatus(state: ReporterState) -> Element {
    rsx! {
        if !matches!(state, ReporterState::Unmounted) {
            LayerContentBoundary {
                span {
                    AvatarStatusDot { label: match state { ReporterState::Named(label) => Some(label.to_string()), _ => None } }
                }
            }
        }
    }
}

/// Shared-owner context fixture, not a renderer/portal or speech demonstration.
#[component]
pub fn LayerSharedContextExamples() -> Element {
    let mut state = use_signal(|| ReporterState::Named("Online"));
    rsx! {
        section { id: "layer-shared-context-examples",
            h2 { "Layer scopes — shared semantic owners" }
            Layout { height: LayoutHeight::Auto, style: "max-width:800px",
                header: rsx! { LayoutHeader { "Outer header slot" } },
                start: rsx! { LayerContentBoundary {
                    LayoutPanel { id: "shared-context-start", width: SizeValue::from(160), has_divider: true, "Shared start area" }
                } },
                end: rsx! { LayerContentBoundary {
                    LayoutPanel { id: "shared-context-end", width: SizeValue::from(220), has_divider: true,
                        "Shared end area"
                        Layout { height: LayoutHeight::Auto,
                            start: rsx! { LayerContentBoundary {
                                LayoutPanel { id: "shared-context-local-start", width: SizeValue::from(80), "Local start" }
                            } },
                            LayerContentBoundary { LayoutPanel { id: "shared-context-local-none", "Local content area" } }
                        }
                    }
                } },
                LayoutContent { "Semantic area survives; surface slot flags do not." }
            }
            Button { id: "shared-context-away", label: "Change reported status", onclick: move |_| state.set(ReporterState::Named("Away")) }
            Button { id: "shared-context-clear", label: "Clear reported status", onclick: move |_| state.set(ReporterState::Unnamed) }
            Button { id: "shared-context-remove", label: "Unmount status reporters", onclick: move |_| state.set(ReporterState::Unmounted) }
            Button { id: "shared-context-restore", label: "Remount status reporters", onclick: move |_| state.set(ReporterState::Named("Back")) }
            input { id: "shared-context-draft", aria_label: "Retained shared-owner draft" }
            Avatar { id: "shared-context-avatar", name: "Profile", size: AvatarSize::Pixels(AvatarPixelSize::Px96), tooltip: AvatarTooltip::None,
                status: rsx! { SharedStatus { state: state() } }
            }
            Avatar { id: "shared-context-explicit", name: "Explicit", status_label: "Pinned", tooltip: AvatarTooltip::None,
                status: rsx! { SharedStatus { state: state() } }
            }
            Avatar { id: "shared-context-caller", name: "Caller", "aria-label": "Caller override", tooltip: AvatarTooltip::None,
                status: rsx! { SharedStatus { state: state() } }
            }
            Avatar { id: "shared-context-outer", name: "Outer", tooltip: AvatarTooltip::None,
                status: rsx! { LayerContentBoundary {
                    Avatar { id: "shared-context-inner", name: "Inner", tooltip: AvatarTooltip::None,
                        status: rsx! { SharedStatus { state: state() } }
                    }
                } }
            }
            LayerContentBoundary { AvatarStatusDot { id: "shared-context-standalone", label: "Standalone" } }
        }
    }
}
