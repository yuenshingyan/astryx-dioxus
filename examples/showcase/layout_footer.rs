use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Card, CardVariant, Center, HStack, Layout, LayoutContent, LayoutFooter,
    LayoutHeader, LayoutHeight, LayoutPanel, SizeValue, SpacingStep, StackMainAlignment,
};

#[path = "../../src/toast/pattern.rs"]
mod toast;

use toast::{DemoToastViewport, DemoToasts, use_demo_toasts};

#[component]
fn FooterPattern(
    id: &'static str,
    toasts: DemoToasts,
    #[props(default)] has_sidebar: bool,
) -> Element {
    rsx! {
        Center { width: SizeValue::from(400), max_width: SizeValue::from("100%"),
            // The catalog supplies the bounded 16:9 preview frame, not the template.
            div { style: "width:100%;min-width:0;aspect-ratio:16/9",
                Layout { height: LayoutHeight::Fill, style: "width:100%",
                    header: rsx! { if has_sidebar {
                        LayoutHeader { has_divider: true, Card { variant: CardVariant::MUTED } }
                    } },
                    start: rsx! { if has_sidebar {
                        LayoutPanel { width: SizeValue::from(140), has_divider: true,
                            Card { variant: CardVariant::MUTED }
                        }
                    } },
                    content: rsx! { LayoutContent { Card { variant: CardVariant::MUTED } } },
                    footer: rsx! {
                        LayoutFooter { id, has_divider: true,
                            HStack { gap: SpacingStep::Two, h_align: StackMainAlignment::End,
                                Button { label: "Cancel", variant: ButtonVariant::Secondary,
                                    onclick: move |_| toasts.show("Demo: your changes would be discarded here") }
                                Button { label: "Save", variant: ButtonVariant::Primary,
                                    onclick: move |_| toasts.show("Demo: your changes would be saved here") }
                            }
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn FooterContractProbe() -> Element {
    let mut has_divider = use_signal(|| true);
    let mut mounted = use_signal(|| None);
    let mut mounted_height = use_signal(String::new);
    let mut clicks = use_signal(|| 0);
    rsx! {
        div { id: "layout-footer-probe", class: "astryx-layout-root",
            Card { width: SizeValue::from(400), height: SizeValue::from(240), max_width: SizeValue::from("100%"), padding: SpacingStep::Six,
                Layout { padding: SpacingStep::Two, content_width: SizeValue::from(240), default_has_dividers: has_divider(),
                    content: rsx! {
                        LayoutContent { id: "layout-footer-probe-scroll",
                            div { style: "height:320px", "Content above the pinned footer" }
                            Layout { LayoutContent { id: "layout-footer-probe-nested", "Nested Layout" } }
                        }
                    },
                    footer: rsx! {
                        LayoutFooter { id: "layout-footer-probe-band", role: "region", label: "Footer contract controls", height: SizeValue::from(72),
                            style: "box-sizing:border-box",
                            attributes: vec![
                                onmounted(move |event: MountedEvent| {
                                    mounted.set(Some(event.data()));
                                }),
                                onclick(move |_| { clicks += 1; }),
                            ],
                            Button { label: "Toggle inherited divider", onclick: move |_| {
                                let was_enabled = has_divider();
                                has_divider.set(!was_enabled);
                                if let Some(target) = mounted() {
                                    spawn(async move {
                                        if let Ok(rect) = target.get_client_rect().await {
                                            mounted_height.set(rect.size.height.to_string());
                                        }
                                    });
                                }
                            } }
                        }
                    },
                }
            }
            output { id: "layout-footer-probe-events", "data-mounted-height": "{mounted_height}", "data-clicks": "{clicks}" }
        }
    }
}

#[component]
pub(super) fn LayoutFooterExamples() -> Element {
    let toasts = use_demo_toasts();
    rsx! {
        section { id: "layout-footer-examples", "data-astryx-theme": "neutral",
            h2 { "LayoutFooter — original patterns" }
            h3 { "LayoutFooter" }
            FooterPattern { id: "layout-footer-showcase", has_sidebar: true, toasts }
            h3 { "LayoutFooter — Actions" }
            FooterPattern { id: "layout-footer-actions", toasts }
            DemoToastViewport { toasts, label: "Notifications", dismiss_label: "Dismiss notification" }
            h3 { "Footer contract probe" }
            FooterContractProbe {}
        }
    }
}
