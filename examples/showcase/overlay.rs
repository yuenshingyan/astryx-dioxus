use dioxus::events::{onclick, onmounted};
use dioxus::prelude::*;

use astryx_dioxus::{
    AspectRatio, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Overlay, OverlayAlign,
    OverlayPosition, OverlayScrimMode, OverlayShowOn, SpacingStep, Text, TextColor, TextType,
    TextWeight, VStack,
};

const LANDSCAPE: Asset = asset!("/tests/fixtures/media-theme/light-scene-horizontal-1.png");
const WORKSPACE: Asset = asset!("/tests/fixtures/overlay/light-working-horizontal-1.png");
const HIGHLIGHTS: Asset = asset!("/tests/fixtures/overlay/illustrative-horizontal-1.png");

#[component]
fn Picture(src: Asset, alt: &'static str) -> Element {
    rsx! { AspectRatio { ratio: 16.0 / 9.0,
        img { src: src.to_string(), alt, style: "width:100%;height:100%;object-fit:cover" }
    } }
}

#[component]
pub(super) fn OverlayExamples() -> Element {
    rsx! {
        section { id: "overlay-examples", "data-astryx-theme": "neutral",
            h2 { "Overlay" }
            h3 { "Overlay" }
            Overlay { id: "overlay-showcase", style: "width:520px;max-width:100%;border-radius:16px", align: OverlayAlign::Center,
                content: rsx! { VStack { gap: SpacingStep::Two, style: "text-align:center",
                    Text { text_type: TextType::SUPPORTING, color: TextColor::INHERIT, weight: TextWeight::Bold,
                        "Design system foundations"
                    }
                    Button { label: "Open gallery", variant: ButtonVariant::Secondary, size: ButtonSize::Small }
                } },
                Picture { src: LANDSCAPE, alt: "Abstract landscape" }
            }
            h3 { "Overlay — Bottom Strip" }
            Overlay { id: "overlay-strip", style: "width:420px;max-width:100%;border-radius:12px", position: OverlayPosition::Bottom, align: OverlayAlign::Start,
                content: rsx! { VStack { gap: SpacingStep::One,
                    Badge { label: "New", variant: BadgeVariant::GREEN }
                    Text { text_type: TextType::BODY, color: TextColor::INHERIT, weight: TextWeight::Bold,
                        "Weekly product highlights"
                    }
                    Text { text_type: TextType::SUPPORTING, color: TextColor::INHERIT,
                        "12 updates across templates and tokens"
                    }
                } },
                Picture { src: HIGHLIGHTS, alt: "Product highlight preview" }
            }
            h3 { "Overlay — Hover Reveal" }
            Overlay { id: "overlay-hover", tabindex: "0", style: "width:420px;max-width:100%;border-radius:12px", show_on: OverlayShowOn::Hover, align: OverlayAlign::Center,
                content: rsx! { Button { label: "Quick view", variant: ButtonVariant::Secondary, size: ButtonSize::Small } },
                Picture { src: WORKSPACE, alt: "Workspace preview" }
            }
            h3 { "Focus only, without scrim" }
            Overlay { id: "overlay-focus", tabindex: "0", style: "width:240px;max-width:100%;height:96px",
                show_on: OverlayShowOn::Focus, scrim: OverlayScrimMode::None,
                content: rsx! { Button { label: "Focus details" } },
                div { "Focus this surface to show its action." }
            }
            OverlayControlledExample {}
        }
    }
}

#[component]
fn OverlayControlledExample() -> Element {
    let mut is_open = use_signal(|| Some(false));
    let mut click_count = use_signal(|| 0);
    let mut is_root_mounted = use_signal(|| false);
    rsx! {
        h3 { "Controlled and automatic reveal" }
        button { id: "overlay-control", r#type: "button",
            onclick: move |_| is_open.set(Some(!is_open().unwrap_or(true))),
            "Toggle overlay"
        }
        button { id: "overlay-auto", r#type: "button", onclick: move |_| is_open.set(None),
            "Use automatic reveal"
        }
        Overlay {
            attributes: vec![
                onmounted(move |event| is_root_mounted.set(is_controlled_root(event))),
                onclick(move |event: MouseEvent| {
                    click_count += 1;
                    event.prevent_default();
                }),
            ],
            id: "overlay-controlled", class: "overlay-demo-media", tabindex: "0",
            "aria-label": "Landscape preview", "data-preview": "landscape",
            style: "width:240px;max-width:100%", is_open: is_open(), position: OverlayPosition::Top,
            show_on: OverlayShowOn::HoverOrFocus, scrim: OverlayScrimMode::Light,
            content: rsx! { Button { label: "Details" } },
            Picture { src: LANDSCAPE, alt: "Landscape" }
        }
        output { id: "overlay-root-events", "Root mounted: {is_root_mounted}; clicks: {click_count}" }
    }
}

fn is_controlled_root(event: MountedEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Element>()
            .is_some_and(|element| {
                element.id() == "overlay-controlled" && element.tag_name() == "DIV"
            })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = event;
        false
    }
}
