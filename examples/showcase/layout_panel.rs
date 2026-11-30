use dioxus::prelude::*;

use astryx_dioxus::{
    Card, CardVariant, Center, Divider, InternationalizationProvider, Layout, LayoutContent,
    LayoutFooter, LayoutHeader, LayoutHeight, LayoutPanel, List, ListItem, MessagesByLocale,
    ResizableOptions, ResizeDirection, ResizeHandleWithOptions, SizeValue, SpacingStep, pixel,
    use_resizable,
};

#[component]
fn PanelPattern(id: &'static str, #[props(default)] is_full: bool) -> Element {
    rsx! {
        Center { width: SizeValue::from(400), max_width: SizeValue::from("100%"),
            Layout { style: "width:100%;min-width:0",
                header: rsx! { if is_full { LayoutHeader { has_divider: true, Card { variant: CardVariant::MUTED } } } },
                footer: rsx! { if is_full { LayoutFooter { has_divider: true, Card { variant: CardVariant::MUTED } } } },
                start: rsx! {
                    LayoutPanel { id, width: SizeValue::from(140), has_divider: true, role: "navigation",
                        label: if is_full { "Dashboard navigation" } else { "Example navigation" },
                        List {
                            ListItem { label: "Overview", "aria-current": "page",
                                style: "background:var(--color-background-muted);border-radius:var(--radius-inner)" }
                            ListItem { label: "Analytics" }
                            if is_full { ListItem { label: "Reports" } }
                            ListItem { label: "Settings" }
                        }
                    }
                },
                LayoutContent { Card { variant: CardVariant::MUTED } }
            }
        }
    }
}

#[component]
fn LayoutPanelNavigation() -> Element {
    rsx! {
        h3 { "LayoutPanel — Navigation" }
        PanelPattern { id: "layout-panel-navigation" }
    }
}

#[component]
fn LayoutPanelShowcase() -> Element {
    rsx! {
        h3 { "LayoutPanel" }
        PanelPattern { id: "layout-panel-showcase", is_full: true }
    }
}

#[component]
fn PanelGeometry(is_narrow: bool) -> Element {
    rsx! {
        Card { id: "layout-panel-geometry", variant: CardVariant::TRANSPARENT, padding: SpacingStep::Two,
            width: SizeValue::from(260),
            Layout { height: LayoutHeight::Auto, padding: SpacingStep::Six, default_has_dividers: true,
                header: rsx! { LayoutHeader { "Header" } },
                start: rsx! {
                    LayoutPanel { id: "layout-panel-gap", width: SizeValue::from("calc(100px + 12px)"),
                        is_scrollable: false,
                        Divider { is_full_bleed: true }
                    }
                },
                end: rsx! {
                    LayoutPanel { id: "layout-panel-divider", width: SizeValue::from(if is_narrow { 0 } else { 160 }),
                        has_divider: true, is_scrollable: false, role: "complementary", label: "Inspector",
                        Divider { is_full_bleed: true }
                    }
                },
                div { id: "layout-panel-neighbor", style: "color:var(--color-border);height:32px" }
            }
            Layout { height: LayoutHeight::Auto, padding: SpacingStep::Six,
                footer: rsx! { LayoutFooter { "Footer" } },
                start: rsx! {
                    LayoutPanel { id: "layout-panel-explicit", width: SizeValue::from(112), padding: SpacingStep::OneAndHalf,
                        is_scrollable: false,
                        Divider { is_full_bleed: true }
                    }
                },
                end: rsx! {
                    LayoutPanel { id: "layout-panel-bleed", width: SizeValue::from(112), padding: SpacingStep::Zero,
                        is_scrollable: false,
                        Divider { is_full_bleed: true }
                    }
                },
                div { style: "height:32px" }
            }
        }
    }
}

#[component]
fn LocalizedPanels() -> Element {
    let mut is_french = use_signal(|| false);
    let messages: MessagesByLocale = [(
        "fr".to_owned(),
        [(
            "@astryx.scrollRegion.label".to_owned(),
            "Contenu".to_owned(),
        )]
        .into(),
    )]
    .into();
    rsx! {
        button { id: "layout-panel-switch-locale", onclick: move |_| is_french.toggle(), "Switch panel language" }
        InternationalizationProvider { locale: if is_french() { "fr" } else { "en" }, messages,
            LayoutPanel { id: "layout-panel-translated", width: SizeValue::from(140), style: "height:96px",
                div { style: "height:240px", "Default scroll name" }
            }
            LayoutPanel { id: "layout-panel-explicit-scroll-label", width: SizeValue::from(140), style: "height:96px",
                scroll_label: "Content",
                div { style: "height:240px", "Caller-supplied scroll name" }
            }
        }
    }
}

#[component]
fn ResizablePanels() -> Element {
    let sidebar = use_resizable(ResizableOptions {
        default_size: pixel(150.0),
        collapsible: true,
        ..ResizableOptions::default()
    });
    let detail = use_resizable(ResizableOptions {
        direction: ResizeDirection::Vertical,
        default_size: pixel(120.0),
        collapsible: true,
        ..ResizableOptions::default()
    });
    rsx! {
        h3 { "Resizable LayoutPanel" }
        button { id: "layout-panel-collapse-sidebar", onclick: move |_| sidebar.collapse(), "Collapse sidebar" }
        Layout { height: LayoutHeight::Auto, default_has_dividers: true,
            start: rsx! {
                LayoutPanel { id: "layout-panel-resizable", resizable: sidebar, width: SizeValue::from("10px"),
                    padding: SpacingStep::Zero,
                    button { "Sidebar action" }
                }
                ResizeHandleWithOptions { label: "Resize sidebar panel", resizable: sidebar, has_divider: true,
                    controls: "layout-panel-resizable" }
            },
            LayoutContent { "Main content" }
        }
        h3 { "LayoutPanel sized from an adjacent region" }
        button { id: "layout-panel-collapse-detail", onclick: move |_| detail.collapse(), "Collapse details" }
        div { style: "display:flex;flex-direction:column;align-items:start",
            LayoutPanel { id: "layout-panel-region-width", width: SizeValue::from(detail.size()),
                padding: SpacingStep::Zero,
                button { "Detail action" }
            }
            ResizeHandleWithOptions { label: "Resize detail panel", resizable: detail, has_divider: true,
                direction: ResizeDirection::Vertical }
        }
    }
}

#[component]
pub(super) fn LayoutPanelExamples() -> Element {
    let mut is_narrow = use_signal(|| false);
    rsx! {
        section { id: "layout-panel-examples", "data-astryx-theme": "neutral",
            h2 { "LayoutPanel" }
            LayoutPanelNavigation {}
            LayoutPanelShowcase {}
            h3 { "Fixed-width overflow" }
            button { id: "layout-panel-toggle-width", onclick: move |_| is_narrow.toggle(), "Toggle width" }
            LayoutPanel { id: "layout-panel-scroll", width: SizeValue::from(if is_narrow() { 0 } else { 140 }),
                style: "height:96px", scroll_label: "Scrollable panel example",
                div { style: "height:240px", "Panel content" }
            }
            LocalizedPanels {}
            h3 { "Side-slot insets and dividers" }
            PanelGeometry { is_narrow: is_narrow() }
            ResizablePanels {}
        }
    }
}
