//! Application-owned content and semantics on the shared Layer primitive.

use dioxus::prelude::*;

use astryx_dioxus::{
    ContextLayerOptions, ContextLayerRenderProps, FixedLayerOptions, FixedLayerRenderProps,
    LayerAlignment, LayerPlacement, LayerPositioning, STYLES, SizeValue, use_layer,
};

const SURFACE: &str = "padding:var(--spacing-3);border-radius:var(--radius-element);background:var(--color-background-popover);color:var(--color-text-primary);box-shadow:var(--shadow-low)";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        main { "data-astryx-theme": "neutral", style: "padding:2rem;display:grid;gap:2rem",
            h1 { "Layer" }
            p { "The application owns the content and interaction. Layer owns anchored or fixed presentation." }
            AnchoredDetails { is_lazy: false, title: "Retained content" }
            AnchoredDetails { is_lazy: true, title: "Lazy content" }
            FixedDetails {}
        }
    }
}

#[component]
fn AnchoredDetails(is_lazy: bool, title: &'static str) -> Element {
    let layer = use_layer(ContextLayerOptions {
        light_dismiss: true,
        lazy_mount: is_lazy,
        ..Default::default()
    });
    let mut message = use_signal(String::new);
    let mounted = layer.clone();
    let toggled = layer.clone();
    let closed = layer.clone();
    let content = rsx! {
        div {
            p { "A richer surface can contain ordinary blocks without entering the trigger paragraph." }
            label { "Project name " input { placeholder: "Project name" } }
            button { r#type: "button", onclick: move |_| {
                if let Err(error) = closed.hide() { message.set(error.to_string()); }
            }, "Close details" }
        }
    };
    let surface = layer.render(
        content,
        ContextLayerRenderProps {
            positioning: LayerPositioning::Anchor {
                placement: LayerPlacement::Below,
                alignment: LayerAlignment::Start,
                offset: Some(SizeValue::from("var(--spacing-1)")),
            },
            style: SURFACE.to_owned(),
            ..Default::default()
        },
    );
    rsx! {
        section {
            h2 { "{title}" }
            p {
                "Project information "
                button { r#type: "button", "aria-controls": layer.id(), "aria-expanded": layer.is_open().to_string(),
                    onmounted: move |event| { if let Err(error) = mounted.on_mounted(event) { message.set(error.to_string()); } },
                    onclick: move |_| {
                        let result = if toggled.is_open() { toggled.hide() } else { toggled.show() };
                        if let Err(error) = result { message.set(error.to_string()); }
                    },
                    "Details"
                }
                {surface}
            }
            if !message().is_empty() { p { role: "alert", "{message}" } }
        }
    }
}

#[component]
fn FixedDetails() -> Element {
    let layer = use_layer(FixedLayerOptions {
        light_dismiss: true,
        ..Default::default()
    });
    let mut message = use_signal(String::new);
    let opened = layer.clone();
    let closed = layer.clone();
    let surface = layer.render(
        rsx! {
            p { "This surface uses application-supplied viewport coordinates." }
            button { r#type: "button", onclick: move |_| {
                if let Err(error) = closed.hide() { message.set(error.to_string()); }
            }, "Close fixed surface" }
        },
        FixedLayerRenderProps {
            x: 48.0,
            y: 160.0,
            style: SURFACE.to_owned(),
            ..Default::default()
        },
    );
    rsx! {
        section {
            h2 { "Fixed coordinates" }
            button { r#type: "button", "aria-controls": layer.id(), "aria-expanded": layer.is_open().to_string(),
                onclick: move |_| { if let Err(error) = opened.show() { message.set(error.to_string()); } },
                "Open fixed surface"
            }
            {surface}
            if !message().is_empty() { p { role: "alert", "{message}" } }
        }
    }
}
