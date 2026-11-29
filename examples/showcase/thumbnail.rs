use dioxus::prelude::*;

use astryx_dioxus::{
    HStack, SpacingStep, StackCrossAlignment, StackWrap, Text, TextColor, TextType, Thumbnail,
    ThumbnailRemoveVisibility, VStack,
};

const FOREST: Asset = asset!("/tests/fixtures/thumbnail/night_forest.png");
const VALLEY: Asset = asset!("/tests/fixtures/thumbnail/misty_valley.png");
const SUNSET: Asset = asset!("/tests/fixtures/thumbnail/golden_sunset.png");
const PEAKS: Asset = asset!("/tests/fixtures/thumbnail/snowy_peaks.png");
const ATTACHMENTS: [(Asset, &str, &str); 4] = [
    (
        FOREST,
        "Forest at night under a crescent moon",
        "forest-night.jpg",
    ),
    (VALLEY, "Misty mountain valley", "misty-valley.jpg"),
    (SUNSET, "Golden sunset over mountains", "golden-sunset.jpg"),
    (PEAKS, "Snowy mountain peaks", "snowy-peaks.jpg"),
];

#[component]
fn AttachmentList(id: &'static str, #[props(default)] can_open: bool) -> Element {
    let mut removed = use_signal(|| [false; 4]);
    let mut selected = use_signal(|| None::<&'static str>);
    rsx! {
        VStack { gap: if can_open { SpacingStep::Three } else { SpacingStep::Four },
            if can_open {
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Click to preview, dismiss to remove" }
            } else {
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Remove buttons use a fixed scrim on light and dark images" }
            }
            VStack { id, gap: SpacingStep::Three,
                HStack { gap: if can_open { SpacingStep::Two } else { SpacingStep::Three },
                    wrap: StackWrap::Wrap, v_align: StackCrossAlignment::Center,
                    for (index, (asset, alt, label)) in ATTACHMENTS.into_iter().enumerate() {
                        if !removed()[index] {
                            Thumbnail { key: "{label}", src: asset.to_string(), alt, label,
                                show_remove_on: ThumbnailRemoveVisibility::Always,
                                on_click: can_open.then(|| EventHandler::new(move |_| selected.set(Some(label)))),
                                on_remove: move |_| removed.write()[index] = true,
                            }
                        }
                    }
                    if !can_open && removed().into_iter().all(|is_removed| is_removed) {
                        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "All removed." }
                    }
                }
                if let Some(label) = selected() {
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Selected: {label}" }
                }
            }
        }
    }
}

#[component]
pub(super) fn ThumbnailExamples() -> Element {
    let mut phase = use_signal(|| 0);
    let mut opens = use_signal(|| 0);
    rsx! {
        section { id: "thumbnail-examples", "data-astryx-theme": "neutral",
            h2 { "Thumbnail" }
            h3 { "Showcase" }
            Thumbnail { src: PEAKS.to_string(), alt: "Snowy mountain peaks", label: "snowy-peaks.jpg" }
            h3 { "Thumbnail — States" }
            VStack { gap: SpacingStep::One,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Lifecycle: empty → uploading → processing → loaded" }
                HStack { gap: SpacingStep::Three, wrap: StackWrap::Wrap, v_align: StackCrossAlignment::End,
                    for (caption, label, is_loading, has_src) in [
                        ("Placeholder", "report.pdf", false, false),
                        ("Skeleton", "uploading.jpg", true, false),
                        ("Uploading", "misty-valley.jpg", true, true),
                        ("Loaded", "misty-valley.jpg", false, true),
                    ] {
                        VStack { key: "{caption}", gap: SpacingStep::One, h_align: StackCrossAlignment::Center,
                            Thumbnail { label, is_loading,
                                src: has_src.then(|| VALLEY.to_string()),
                                alt: has_src.then(|| "Misty mountain valley".to_owned()),
                            }
                            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{caption}" }
                        }
                    }
                }
            }
            h3 { "Thumbnail — Removable" }
            AttachmentList { id: "thumbnail-removable" }
            h3 { "Thumbnail — Gallery" }
            AttachmentList { id: "thumbnail-gallery", can_open: true }
            h3 { "Thumbnail — Disabled" }
            VStack { gap: SpacingStep::Four,
                for (caption, is_disabled, show_remove_on) in [
                    ("Enabled", false, ThumbnailRemoveVisibility::Always),
                    ("Disabled", true, ThumbnailRemoveVisibility::Hover),
                ] {
                    VStack { key: "{caption}", gap: SpacingStep::One,
                        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{caption}" }
                        HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                            Thumbnail { src: SUNSET.to_string(), alt: "Golden sunset over mountains", label: "golden-sunset.jpg",
                                is_disabled, show_remove_on, on_remove: |_| {}, }
                            Thumbnail { label: "document.pdf", is_disabled, show_remove_on, on_remove: |_| {}, }
                        }
                    }
                }
            }
            h3 { "Source and upload changes" }
            button { id: "thumbnail-cycle", onclick: move |_| phase.set((phase() + 1) % 3), "Change preview" }
            Thumbnail { id: "thumbnail-state", src: if phase() == 0 { "/missing-thumbnail.png".to_owned() } else { PEAKS.to_string() },
                alt: "Snowy mountain peaks", label: "Test preview", is_loading: phase() == 2,
                on_click: move |_| opens += 1, on_remove: |_| {}, }
            output { id: "thumbnail-opens", "{opens}" }
        }
    }
}
