use dioxus::events::{onclick, onmounted};
use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Card, CardVariant, Center, HStack, Heading, HeadingLevel,
    LayerContentBoundary, Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutHeight,
    LayoutPanel, Section, SizeValue, SpacingStep, StackCrossAlignment, StackMainAlignment,
};

#[path = "../../src/toast/pattern.rs"]
mod toast;

use toast::{DemoToastViewport, DemoToasts, use_demo_toasts};

const EXPORT_MESSAGE: &str = "Demo: an export would start here";
const NEW_ITEM_MESSAGE: &str = "Demo: a new item form would open here";

#[component]
fn HeaderPattern(
    id: &'static str,
    toasts: DemoToasts,
    #[props(default)] has_export: bool,
) -> Element {
    rsx! {
        Center { width: SizeValue::from(400), max_width: SizeValue::from("100%"),
            // The standalone showcase supplies the catalog's 16:9 preview frame.
            div { style: "width:100%;aspect-ratio:16 / 9;display:grid;grid-template-rows:minmax(0,1fr)",
                Layout { style: "width:100%", height: LayoutHeight::Fill,
                    header: rsx! {
                        LayoutHeader { id, has_divider: true,
                            HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center, h_align: StackMainAlignment::Between,
                                Heading { level: HeadingLevel::Four, "Dashboard" }
                                if has_export {
                                    HStack { gap: SpacingStep::Two,
                                        Button { label: "Export", variant: ButtonVariant::Secondary,
                                            onclick: move |_| toasts.show(EXPORT_MESSAGE) }
                                        Button { label: "New Item", variant: ButtonVariant::Primary,
                                            onclick: move |_| toasts.show(NEW_ITEM_MESSAGE) }
                                    }
                                } else {
                                    Button { label: "New Item", variant: ButtonVariant::Primary,
                                        onclick: move |_| toasts.show(NEW_ITEM_MESSAGE) }
                                }
                            }
                        }
                    },
                    start: rsx! { if has_export {
                        LayoutPanel { has_divider: true, width: SizeValue::from(140), Card { variant: CardVariant::MUTED } }
                    } },
                    footer: rsx! { if has_export { LayoutFooter { has_divider: true, Card { variant: CardVariant::MUTED } } } },
                    LayoutContent { Card { variant: CardVariant::MUTED } }
                }
            }
        }
    }
}

#[component]
fn HeaderProbes() -> Element {
    let mut has_divider = use_signal(|| true);
    let mut is_root_mounted = use_signal(|| false);
    let mut clicks = use_signal(|| 0);
    rsx! {
        h3 { "Header contract" }
        button { id: "layout-header-toggle", onclick: move |_| has_divider.toggle(), "Toggle Layout divider default" }
        Section { width: SizeValue::from(400), max_width: SizeValue::from("100%"), padding: SpacingStep::Six,
            Layout { height: LayoutHeight::Auto, padding: SpacingStep::Two, content_width: SizeValue::from(240), default_has_dividers: has_divider(),
                header: rsx! {
                    LayoutHeader { id: "layout-header-contract", role: "region", label: "Fallback name", "aria-label": "Workspace tools",
                        "data-divider": "caller-value", "data-root-mounted": "{is_root_mounted}", "data-clicks": "{clicks}",
                        attributes: vec![onmounted(move |event| is_root_mounted.set(is_native_root(event))), onclick(move |_| clicks += 1)],
                        Heading { level: HeadingLevel::Four, "Workspace" }
                        button { id: "layout-header-docked", "data-container-corner": "", style: "display:block", "Settings" }
                    }
                },
                LayoutContent { id: "layout-header-neighbor", is_scrollable: false,
                    Layout { height: LayoutHeight::Auto, default_has_dividers: true,
                        header: rsx! { LayoutHeader { id: "layout-header-nested", "Nested header" } },
                        LayoutContent { id: "layout-header-nested-neighbor", is_scrollable: false, "Nested content" }
                    }
                    LayerContentBoundary { LayoutHeader { id: "layout-header-layer", "Independent layer default" } }
                }
            }
            LayoutHeader { id: "layout-header-edge-zero", has_divider: true, padding: SpacingStep::Three, padding_block_end: SpacingStep::Zero,
                div { "data-container-corner": "", "Docked edge" }
            }
            LayoutHeader { id: "layout-header-full-bleed", padding: SpacingStep::Zero, "Full bleed" }
        }
        div { style: "height:72px",
            LayoutHeader { id: "layout-header-height-keyword", height: SizeValue::from("/* caller */ INHERIT"), padding: SpacingStep::Zero, "Inherited height" }
        }
    }
}

fn is_native_root(event: MountedEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Element>()
            .is_some_and(|node| node.tag_name() == "DIV" && node.id() == "layout-header-contract")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        drop(event);
        false
    }
}

#[component]
pub(super) fn LayoutHeaderExamples() -> Element {
    let toasts = use_demo_toasts();
    rsx! {
        section { id: "layout-header-examples", "data-astryx-theme": "neutral",
            h2 { "LayoutHeader — original patterns" }
            h3 { "Showcase" }
            HeaderPattern { id: "layout-header-showcase", has_export: true, toasts }
            h3 { "With Actions" }
            HeaderPattern { id: "layout-header-actions", toasts }
            DemoToastViewport { toasts, label: "Notifications", dismiss_label: "Dismiss notification" }
            HeaderProbes {}
        }
    }
}
