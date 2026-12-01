use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Button, Drawer, DrawerHeader, Layout, LayoutContent, LayoutHeight,
    SpacingStep, Text, TextColor, TextTag,
};

#[component]
fn DrawerHeaderShowcase() -> Element {
    rsx! {
        div { class: "astryx-layout-root",
            style: "width:360px;max-width:100%;box-sizing:border-box;background:var(--color-background-card);border:var(--border-width) solid var(--color-border)",
            Layout { height: LayoutHeight::Auto,
                header: rsx! {
                    DrawerHeader { id: "drawer-header-preview", title: rsx! { "Host details" },
                        subtitle: rsx! { "web-prod-04" }, has_divider: true, on_open_change: |_| {},
                    }
                },
                content: rsx! {
                    LayoutContent {
                        div { style: "padding:var(--spacing-4);background:var(--color-background-muted)",
                            Text { color: TextColor::SECONDARY, "Drawer body content goes here." }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn DrawerHeaderWithCloseButton() -> Element {
    let mut is_open = use_signal(|| false);
    let set_open = use_callback(move |next: bool| is_open.set(next));
    rsx! {
        Button { id: "drawer-header-close-trigger", label: "Open drawer", onclick: move |_| set_open.call(true) }
        Drawer { is_open: is_open(), on_open_change: set_open, label: "Details", width: Some(360.into()),
            Layout {
                header: rsx! { DrawerHeader { title: rsx! { "Details" }, on_open_change: set_open } },
                content: rsx! {
                    LayoutContent {
                        Text { "Passing onOpenChange renders the close button, which calls it with false." }
                    }
                },
            }
        }
    }
}

#[component]
fn DrawerHeaderSubtitleEndContent() -> Element {
    let mut is_open = use_signal(|| false);
    let set_open = use_callback(move |next: bool| is_open.set(next));
    rsx! {
        Button { id: "drawer-header-host-trigger", label: "Open host details", onclick: move |_| set_open.call(true) }
        Drawer { is_open: is_open(), on_open_change: set_open, label: "Host details: web-prod-04",
            width: Some(360.into()), padding: SpacingStep::Three,
            Layout {
                header: rsx! {
                    DrawerHeader { title: rsx! { "web-prod-04" }, subtitle: rsx! { "us-east-1" },
                        end_content: rsx! { Badge { label: "Healthy", variant: BadgeVariant::SUCCESS } },
                        on_open_change: set_open,
                    }
                },
                content: rsx! {
                    LayoutContent {
                        Text { id: "drawer-header-readiness", tag: TextTag::P, tabindex: "-1", "data-autofocus": "true",
                            "All 6 instances are passing readiness checks."
                        }
                    }
                },
            }
        }
    }
}

#[component]
pub(super) fn DrawerHeaderExamples() -> Element {
    rsx! {
        section { id: "drawer-header-examples", "data-astryx-theme": "neutral",
            h2 { "DrawerHeader" }
            DrawerHeaderShowcase {}
            h3 { "With close button" }
            DrawerHeaderWithCloseButton {}
            h3 { "With subtitle and end content" }
            Layout { height: LayoutHeight::Auto, style: "max-width:360px",
                header: rsx! {
                    DrawerHeader { id: "drawer-header-inline-host", title: rsx! { "web-prod-04" },
                        subtitle: rsx! { "us-east-1" }, end_content: rsx! { Badge { label: "Healthy" } },
                    }
                },
            }
            DrawerHeaderSubtitleEndContent {}
        }
    }
}
