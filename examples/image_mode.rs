//! Isolated caller-owned image sampling controls for browser verification.
use dioxus::prelude::*;

use astryx_dioxus::{
    ImageMode, ImageSampleRegion, MediaTheme, MediaThemeMode, STYLES, UseImageModeOptions,
    use_image_mode,
};

const BRIGHT_PHOTO: Asset = asset!("/tests/fixtures/media-theme/light-scene-horizontal-1.png");

fn mode_name(mode: Option<ImageMode>) -> &'static str {
    match mode {
        None => "none",
        Some(ImageMode::Dark) => "dark",
        Some(ImageMode::Light) => "light",
    }
}

#[component]
fn ImageProbe() -> Element {
    let mut source = use_signal(|| None::<String>);
    let mut fallback = use_signal(|| None::<ImageMode>);
    let mut region = use_signal(|| None::<ImageSampleRegion>);
    let mut threshold = use_signal(|| 0.5);
    let mut render_tick = use_signal(|| 0_usize);
    let detected = use_image_mode(
        source().as_deref(),
        UseImageModeOptions {
            region: region(),
            threshold: threshold(),
            fallback: fallback(),
        },
    );
    let media = match detected {
        None => MediaThemeMode::Off,
        Some(ImageMode::Dark) => MediaThemeMode::Dark,
        Some(ImageMode::Light) => MediaThemeMode::Light,
    };
    rsx! {
        section { id: "image-mode-probe",
            input { id: "image-mode-source", aria_label: "Image source URL", value: source().unwrap_or_default(),
                oninput: move |event| source.set(Some(event.value())),
            }
            button { id: "image-mode-clear", r#type: "button", onclick: move |_| source.set(None), "Clear source" }
            button { id: "image-mode-photo", r#type: "button", onclick: move |_| source.set(Some(BRIGHT_PHOTO.to_string())), "Use bright photo" }
            button { id: "image-mode-fallback", r#type: "button", onclick: move |_| fallback.set(match fallback() {
                None => Some(ImageMode::Dark), Some(ImageMode::Dark) => Some(ImageMode::Light), Some(ImageMode::Light) => None,
            }), "Fallback: {mode_name(fallback())}" }
            input { id: "image-mode-threshold", aria_label: "Sampling threshold", value: threshold().to_string(),
                oninput: move |event| { if let Ok(value) = event.value().parse::<f64>() { threshold.set(value); } },
            }
            button { id: "image-mode-whole", r#type: "button", onclick: move |_| region.set(None), "Sample whole image" }
            button { id: "image-mode-region", r#type: "button", onclick: move |_| region.set(Some(ImageSampleRegion { x: 0.5, y: 0.5, width: 0.5, height: 0.5 })), "Sample bottom-right region" }
            button { id: "image-mode-invalid-region", r#type: "button", onclick: move |_| region.set(Some(ImageSampleRegion { x: 1.0, y: 0.0, width: 1.0, height: 1.0 })), "Set invalid region" }
            button { id: "image-mode-render", r#type: "button", onclick: move |_| render_tick += 1, "Render again" }
            output { id: "image-mode-result", "data-mode": mode_name(detected), "data-tick": render_tick().to_string(), "Detected: {mode_name(detected)}" }
            div { id: "image-mode-pair", MediaTheme { mode: media, span { "Photo caption" } } }
        }
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_mounted = use_signal(|| true);
    rsx! {
        document::Style { "{STYLES}" }
        main {
            h1 { "Live image sampler" }
            button { id: "image-mode-mount", r#type: "button", onclick: move |_| is_mounted.toggle(), "Mount or unmount sampler" }
            if is_mounted() { ImageProbe {} }
        }
    }
}
