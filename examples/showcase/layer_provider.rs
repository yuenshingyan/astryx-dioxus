use dioxus::prelude::*;

use astryx_dioxus::{
    Button, LayerInset, LayerProvider, LayerProviderWithOptions, LayerToastConfig, Popover,
    PopoverTriggerRenderProps, ToastInset, ToastOptions, ToastPosition, use_toast,
};

#[component]
pub(super) fn LayerProviderExamples() -> Element {
    let mut reserve = use_signal(|| true);
    let inset = reserve().then(|| LayerInset {
        block_end: Some(56.into()),
        inline_end: Some(80.into()),
        ..LayerInset::default()
    });
    rsx! {
        section { id: "layer-provider-examples",
            h2 { "Layer Provider" }
            p { "Example: reserve 56px at block-end for a persistent floating bottom bar. This is not a provider default." }
            Button { label: "Toggle viewport reservation", onclick: move |_| reserve.toggle() }
            if reserve() {
                aside {
                    id: "layer-provider-bottom-bar",
                    "aria-label": "Example persistent bottom bar",
                    style: "position:fixed;inset-block-end:0;inset-inline:0;block-size:56px;box-sizing:border-box;display:grid;place-items:center;background:var(--color-background-surface);border-block-start:1px solid var(--color-border);z-index:1;",
                    "Persistent bottom bar — popovers reserve this edge"
                }
            }
            LayerProvider { inset,
                LayerProvider {
                    InsetPreview { label: "Inherited inset" }
                }
                LayerProvider { inset: LayerInset { inline_start: Some(24.into()), ..LayerInset::default() },
                    InsetPreview { label: "Local inset" }
                }
                LayerProvider { inset: LayerInset::default(),
                    InsetPreview { label: "Cleared inset" }
                }
            }
            InsetPreview { label: "No provider" }
            ToastPlacementExample {}
            ToastBottomBarExample {}
            ReactiveToastExample {}
        }
    }
}

#[component]
fn ToastPlacementExample() -> Element {
    rsx! {
        section { id: "layer-provider-toast-placement",
            h3 { "Layer Provider — Toast configuration" }
            LayerProviderWithOptions { toast: (ToastPosition::TopEnd, 3_usize, ToastInset::default()),
                ToastPreview { id: "layer-provider-show-five", label: "Show five notifications", count: 5 }
            }
        }
    }
}

#[component]
fn ToastBottomBarExample() -> Element {
    let mut is_bar_visible = use_signal(|| false);
    let inset = is_bar_visible().then(|| LayerInset {
        block_end: Some(56.into()),
        ..LayerInset::default()
    });
    rsx! {
        section { id: "layer-provider-toast-bottom-bar",
            h3 { "Layer Provider — Toast above a persistent bar" }
            LayerProviderWithOptions { inset,
                Button { id: "layer-provider-toast-bar-toggle", label: "Toggle toast bottom bar",
                    onclick: move |_| is_bar_visible.toggle() }
                ToastPreview { id: "layer-provider-show-above-bar", label: "Show notification above bar", count: 1 }
                if is_bar_visible() {
                    footer { id: "layer-provider-toast-floating-bar",
                        style: "position:fixed;inset:auto 0 0;block-size:56px;z-index:1;display:grid;place-items:center;background:var(--color-background-surface);box-shadow:var(--shadow-high);",
                        "Persistent bottom bar"
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ToastPreset {
    Inherit,
    Zero,
    ZeroBottom,
    Shifted,
}

impl ToastPreset {
    fn config(self) -> LayerToastConfig {
        match self {
            Self::Inherit => (ToastPosition::TopEnd, 3, ToastInset::default()).into(),
            Self::Zero => (
                ToastPosition::TopStart,
                0,
                ToastInset {
                    top: Some(0),
                    bottom: Some(0),
                    start: Some(0),
                    end: Some(0),
                },
            )
                .into(),
            Self::ZeroBottom => (
                ToastPosition::BottomEnd,
                0,
                ToastInset {
                    top: Some(0),
                    bottom: Some(0),
                    start: Some(0),
                    end: Some(0),
                },
            )
                .into(),
            Self::Shifted => (
                ToastPosition::BottomStart,
                5,
                ToastInset {
                    top: Some(13),
                    end: Some(9),
                    ..ToastInset::default()
                },
            )
                .into(),
        }
    }
}

#[component]
fn ReactiveToastExample() -> Element {
    let mut preset = use_signal(|| ToastPreset::Inherit);
    rsx! {
        section { id: "layer-provider-toast-reactive",
            h3 { "Toast settings preserve application state" }
            LayerProviderWithOptions {
                inset: LayerInset { block_start: Some(40.into()), block_end: Some(56.into()),
                    inline_start: Some(20.into()), inline_end: Some("2rem".into()) },
                toast: preset().config(),
                InsetPreview { label: "Configured provider layer" }
                LayerProviderWithOptions { toast: (ToastPosition::BottomEnd, 1_usize, ToastInset { end: Some(99), ..ToastInset::default() }),
                    label { r#for: "layer-provider-retained-input", "Application draft"
                        input { id: "layer-provider-retained-input" }
                    }
                    ToastPreview { id: "layer-provider-show-seven", label: "Show seven retained notifications", count: 7, should_persist: true }
                }
                for (id, label, value) in [
                    ("inherit", "Inherit all edges", ToastPreset::Inherit),
                    ("zero", "Clear toast edges", ToastPreset::Zero),
                    ("zero-bottom", "Clear bottom toast edges", ToastPreset::ZeroBottom),
                    ("shift", "Override two toast edges", ToastPreset::Shifted),
                ] {
                    Button { id: "layer-provider-preset-{id}", label,
                        onclick: move |_| preset.set(value) }
                }
            }
        }
    }
}

#[component]
fn ToastPreview(
    id: String,
    label: String,
    count: usize,
    #[props(default)] should_persist: bool,
) -> Element {
    let show = use_toast();
    rsx! {
        Button { id, label, onclick: move |_| {
            if let Some(show) = &show {
                for number in 1..=count {
                    let mut options = ToastOptions::new(rsx! { "Notification {number}" });
                    if should_persist { options.is_auto_hide = Some(false); }
                    show(options);
                }
            }
        } }
    }
}

#[component]
fn InsetPreview(label: String) -> Element {
    let trigger_label = label.clone();
    rsx! {
        Popover { label, width: Some("100vi".into()),
            trigger: move |props: PopoverTriggerRenderProps| rsx! {
                Button { id: props.anchor_id, label: trigger_label.clone(), onclick: props.onclick,
                    "aria-haspopup": "dialog", "aria-controls": props.controls,
                    "aria-expanded": props.is_expanded.to_string(),
                }
            },
            content: rsx! { p { "This popover uses the nearest provider’s viewport budget." } },
        }
    }
}
