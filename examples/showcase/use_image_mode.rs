use dioxus::prelude::*;

use astryx_dioxus::{
    AspectRatio, ImageMode, ImageSampleRegion, MediaTheme, MediaThemeMode, SpacingStep, Switch,
    Text, TextType, TextWeight, UseImageModeOptions, VStack, use_image_mode,
};

const NIGHT_PHOTO: Asset = asset!("/tests/fixtures/media-theme/moody-scene-horizontal-1.png");
const BEACH_PHOTO: Asset = asset!("/tests/fixtures/media-theme/light-scene-horizontal-1.png");
const CAPTION_REGION: ImageSampleRegion = ImageSampleRegion {
    x: 0.0,
    y: 0.0,
    width: 1.0,
    height: 0.3,
};

#[component]
pub(super) fn UseImageModeExamples() -> Element {
    let mut is_beach = use_signal(|| false);
    let (photo, alt, title) = if is_beach() {
        (
            BEACH_PHOTO,
            "A beach under a pale sky",
            "Afternoon at the beach",
        )
    } else {
        (
            NIGHT_PHOTO,
            "Snowy peaks at night",
            "Night in the mountains",
        )
    };
    let src = photo.to_string();
    let detected = use_image_mode(
        Some(&src),
        UseImageModeOptions {
            region: Some(CAPTION_REGION),
            threshold: 0.4,
            fallback: Some(ImageMode::Dark),
        },
    );
    let (mode, side) = match detected {
        Some(ImageMode::Dark) => (MediaThemeMode::Dark, "dark"),
        Some(ImageMode::Light) => (MediaThemeMode::Light, "light"),
        None => (MediaThemeMode::Off, "unknown"),
    };

    rsx! {
        section { id: "use-image-mode-examples",
            h2 { "useImageMode — Photo Caption" }
            VStack { gap: SpacingStep::Three,
                AspectRatio {
                    ratio: 3.0 / 2.0,
                    style: "width:360px;max-width:100%;border-radius:var(--radius-container);overflow:hidden",
                    img { src, alt, style: "width:100%;height:100%;object-fit:cover" }
                    div { style: "position:absolute;inset:0 0 auto;padding:var(--spacing-4)",
                        MediaTheme { mode,
                            VStack { gap: SpacingStep::One,
                                Text { weight: TextWeight::Bold, "{title}" }
                                Text { text_type: TextType::SUPPORTING, "Sky behind the caption: {side}" }
                            }
                        }
                    }
                }
                Switch { id: "use-image-mode-beach", label: "Beach photo", value: is_beach(),
                    on_change: move |value| is_beach.set(value),
                }
            }
        }
    }
}
