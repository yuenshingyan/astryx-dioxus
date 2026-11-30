use dioxus::events::{onclick, onmounted};
use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Card, CardVariant, Center, HStack, Heading, HeadingLevel,
    LayerContentBoundary, Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutHeight,
    LayoutPanel, Section, SizeValue, SpacingStep, StackCrossAlignment, StackMainAlignment,
    ToastOptions, ToastViewport, Toolbar, TopNav, use_toast,
};

const EXPORT_MESSAGE: &str = "Demo: an export would start here";
const NEW_ITEM_MESSAGE: &str = "Demo: a new item form would open here";

#[component]
fn LayoutHeaderShowcase() -> Element {
    rsx! {
        h3 { id: "layout-header-showcase-title", "LayoutHeader" }
        HeaderPattern { id: "layout-header-showcase", has_export: true }
    }
}

#[component]
fn LayoutHeaderWithActions() -> Element {
    rsx! {
        h3 { id: "layout-header-actions-title", "LayoutHeader — With Actions" }
        HeaderPattern { id: "layout-header-actions" }
    }
}

#[component]
fn HeaderPattern(id: &'static str, #[props(default)] has_export: bool) -> Element {
    let show_export = use_toast();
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
                                            onclick: move |_| {
                                                if let Some(show) = &show_export {
                                                    show(ToastOptions::new(rsx! { "{EXPORT_MESSAGE}" }));
                                                }
                                            }
                                        }
                                        HeaderNewItemAction {}
                                    }
                                } else {
                                    HeaderNewItemAction {}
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
fn HeaderNewItemAction() -> Element {
    let show = use_toast();
    rsx! {
        Button { label: "New Item", variant: ButtonVariant::Primary,
            onclick: move |_| {
                if let Some(show) = &show {
                    show(ToastOptions::new(rsx! { "{NEW_ITEM_MESSAGE}" }));
                }
            }
        }
    }
}

const HEADER_PADDING_STEPS: [SpacingStep; 11] = [
    SpacingStep::Zero,
    SpacingStep::Half,
    SpacingStep::One,
    SpacingStep::OneAndHalf,
    SpacingStep::Two,
    SpacingStep::Three,
    SpacingStep::Four,
    SpacingStep::Five,
    SpacingStep::Six,
    SpacingStep::Eight,
    SpacingStep::Ten,
];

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
        div { style: "height:200px",
            LayoutHeader { id: "layout-header-custom-content", height: SizeValue::from("calc(100% - 24px)"), padding: SpacingStep::Zero,
                TopNav { label: "App navigation", a { href: "#layout-header-examples", "Workspace" } }
                Toolbar { label: "Dashboard tools", start_content: rsx! { Button { label: "Filter" } } }
            }
        }
        div { style: "position:fixed;inset:0 auto auto 0;visibility:hidden", "aria-hidden": "true",
            for (index, padding) in HEADER_PADDING_STEPS.into_iter().enumerate() {
                LayoutHeader {
                    key: "{index}", id: "layout-header-spacing-{index}", has_divider: true, padding,
                    padding_block_end: HEADER_PADDING_STEPS[(index + 1) % HEADER_PADDING_STEPS.len()],
                    div { "data-container-corner": "", "Spacing probe" }
                }
            }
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
    rsx! {
        section { id: "layout-header-examples", "data-astryx-theme": "neutral",
            h2 { "LayoutHeader — original patterns" }
            ToastViewport { dismiss_label: "Dismiss notification",
                LayoutHeaderShowcase {}
                LayoutHeaderWithActions {}
            }
            HeaderProbes {}
        }
    }
}
