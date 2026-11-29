use dioxus::prelude::*;

use astryx_dioxus::{
    Button, Grid, GridColumns, Lightbox, LightboxItem, LightboxMedia, LightboxMediaType,
    LightboxWithOptions, SizeValue, SpacingStep, Thumbnail,
};

const COAST: Asset = asset!("/tests/fixtures/lightbox/lightbox.png");
const COAST_ALT: &str = "Coastal shoreline with ocean waves";
const COAST_CAPTION: &str =
    "A scenic coastline with waves rolling onto a sandy beach beneath a clear sky.";
const BACKPACK: Asset = asset!("/examples/showcase/lightbox_assets/Neutral-Backpack.jpg");
const BUILDING: Asset = asset!("/examples/showcase/lightbox_assets/building.jpg");
const LANDSCAPE: Asset = asset!("/examples/showcase/lightbox_assets/illustrative-vertical-1.jpg");
const BLANKET: Asset = asset!("/examples/showcase/lightbox_assets/Neutral-Blanket.jpg");
const HEADPHONES: Asset = asset!("/examples/showcase/lightbox_assets/Neutral-Headphones.jpg");
const TUMBLER: Asset = asset!("/examples/showcase/lightbox_assets/Neutral-Tumbler.jpg");
const WALLET: Asset = asset!("/examples/showcase/lightbox_assets/Neutral-Wallet.jpg");
const WATCH: Asset = asset!("/examples/showcase/lightbox_assets/Neutral-Watch.jpg");
const FLOWER: Asset = asset!("/examples/showcase/lightbox_assets/Nature-1.mp4");

fn photo(src: Asset, alt: &str, caption: &str) -> LightboxItem {
    LightboxItem {
        caption: Some(caption.into()),
        ..LightboxItem::image(src.to_string(), alt)
    }
}

#[component]
pub(super) fn LightboxExamples() -> Element {
    rsx! {
        section { id: "lightbox-examples",
            h2 { "Lightbox" }
            LightboxShowcase {}
            h3 { "Lightbox — Gallery" }
            LightboxGallery {}
            h3 { "useLightbox — Gallery Grid" }
            LightboxHookUsage {}
            h3 { "Lightbox — Video" }
            LightboxVideo {}
            h3 { "Lightbox — Zoom" }
            LightboxZoom {}
        }
    }
}

#[component]
fn LightboxShowcase() -> Element {
    let mut open = use_signal(|| false);
    let mut long_caption_open = use_signal(|| false);
    rsx! {
        div {
            Button { id: "lightbox-trigger", label: "View image", onclick: move |_| open.set(true) }
            LightboxWithOptions { is_open: open(), on_open_change: move |next| open.set(next),
                media: photo(COAST, COAST_ALT, COAST_CAPTION),
            }
            Button { id: "lightbox-long-caption-trigger", label: "View image with a long caption",
                onclick: move |_| long_caption_open.set(true),
            }
            Lightbox { is_open: long_caption_open(), on_open_change: move |next| long_caption_open.set(next),
                media: LightboxMedia {
                    src: COAST.to_string(),
                    alt: COAST_ALT.into(),
                    caption: Some(rsx! {
                        "{COAST_CAPTION} The view follows the beach down to a rocky headland. "
                        "Bands of white foam mark where waves have broken, and the wet sand reflects "
                        "the open sky. Farther offshore, the water changes from turquoise to deep blue. "
                        "At low tide a narrow path opens below the cliffs, linking two coves that are "
                        "otherwise separated by the sea. From the headland you can see the curve of "
                        "the bay and the thin line where the swells meet the shore. The path is visible "
                        "only briefly; when the water returns, the two coves are cut off from each other. "
                        "The trail follows the rise and fall of the tide."
                    }),
                },
            }
        }
    }
}

#[component]
fn LightboxGallery() -> Element {
    let mut index = use_signal(|| 0);
    let mut is_open = use_signal(|| false);
    let photos = [
        photo(
            BACKPACK,
            "Backpack",
            "A backpack displayed on a neutral background.",
        ),
        photo(
            BUILDING,
            "Modern building",
            "A modern building with a contemporary architectural design.",
        ),
        photo(COAST, COAST_ALT, COAST_CAPTION),
        photo(
            LANDSCAPE,
            "Illustrated lakeside landscape at sunset",
            "A stylized landscape illustration featuring pink clouds reflected over a calm lake at sunset.",
        ),
    ];
    rsx! {
        Grid { id: "lightbox-gallery-grid", columns: GridColumns::Fixed(2), gap: SpacingStep::Two, width: SizeValue::from(136),
            for (i, item) in photos.iter().enumerate() {
                Thumbnail { key: "{item.alt}", src: item.src.clone(), alt: item.alt.clone(),
                    on_click: move |_| { index.set(i); is_open.set(true); },
                }
            }
        }
        LightboxWithOptions { is_open: is_open(), on_open_change: move |next| is_open.set(next),
            media: photos, index: index(), on_index_change: move |next| index.set(next),
        }
    }
}

#[derive(Clone, Copy)]
struct GalleryHandle {
    index: Signal<usize>,
    is_open: Signal<bool>,
}

#[derive(Clone, PartialEq)]
struct GalleryTrigger {
    role: &'static str,
    tab_index: i32,
    has_popup: &'static str,
    is_expanded: bool,
    onclick: EventHandler<MouseEvent>,
    onkeydown: EventHandler<KeyboardEvent>,
}

impl GalleryHandle {
    fn trigger_props(mut self, index: usize) -> GalleryTrigger {
        let onclick = Callback::new(move |_| self.open(index));
        let onkeydown = Callback::new(move |event: KeyboardEvent| {
            if event.key() == Key::Enter || event.key() == Key::Character(" ".into()) {
                event.prevent_default();
                self.open(index);
            }
        });
        GalleryTrigger {
            role: "button",
            tab_index: 0,
            has_popup: "dialog",
            is_expanded: (self.is_open)() && (self.index)() == index,
            onclick,
            onkeydown,
        }
    }

    fn open(&mut self, index: usize) {
        self.index.set(index);
        self.is_open.set(true);
    }

    fn render(mut self, photos: Vec<LightboxItem>) -> Element {
        rsx! {
            LightboxWithOptions {
                media: photos, is_open: (self.is_open)(), index: (self.index)(),
                on_open_change: move |next| self.is_open.set(next),
                on_index_change: move |next| self.index.set(next),
            }
        }
    }
}

// Showcase-local adapter; the standalone public hook has a separate migration entry.
fn use_gallery_lightbox() -> GalleryHandle {
    GalleryHandle {
        index: use_signal(|| 0),
        is_open: use_signal(|| false),
    }
}

#[component]
fn LightboxHookUsage() -> Element {
    let gallery = use_gallery_lightbox();
    let photos = vec![
        photo(BACKPACK, "Backpack", "Backpack on a neutral background"),
        photo(BLANKET, "Blanket", "Cozy blanket on a neutral background"),
        photo(
            HEADPHONES,
            "Headphones",
            "Wireless headphones on a neutral background",
        ),
        photo(
            TUMBLER,
            "Tumbler",
            "Stainless tumbler on a neutral background",
        ),
        photo(WALLET, "Wallet", "Leather wallet on a neutral background"),
        photo(WATCH, "Watch", "Wristwatch on a neutral background"),
    ];
    let viewer = gallery.render(photos.clone());
    rsx! {
        Grid { id: "lightbox-hook-grid", columns: GridColumns::Fixed(3), gap: SpacingStep::Two,
            width: SizeValue::from(304), max_width: SizeValue::from("100%"),
            for (i, item) in photos.into_iter().enumerate() {
                GalleryImage { key: "{item.alt}", item, trigger: gallery.trigger_props(i) }
            }
        }
        {viewer}
    }
}

#[component]
fn GalleryImage(item: LightboxItem, trigger: GalleryTrigger) -> Element {
    rsx! {
        img { src: item.src, alt: item.alt, width: 96, height: 96,
            style: "max-width:100%;object-fit:cover;cursor:pointer",
            role: trigger.role, tabindex: trigger.tab_index,
            "aria-haspopup": trigger.has_popup, "aria-expanded": trigger.is_expanded.to_string(),
            onclick: trigger.onclick, onkeydown: trigger.onkeydown,
        }
    }
}

#[component]
fn LightboxVideo() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        Button { id: "lightbox-video-trigger", label: "Play video", onclick: move |_| is_open.set(true) }
        LightboxWithOptions { is_open: is_open(), on_open_change: move |next| is_open.set(next),
            media: LightboxItem {
                src: FLOWER.to_string(),
                alt: "Flower blooming in time-lapse".into(),
                caption: Some("A flower blooming in time-lapse".into()),
                media_type: LightboxMediaType::Video,
            },
        }
    }
}

#[component]
fn LightboxZoom() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        Thumbnail { id: "lightbox-zoom-thumbnail", src: COAST.to_string(), alt: COAST_ALT.to_owned(),
            on_click: move |_| is_open.set(true),
        }
        LightboxWithOptions { is_open: is_open(), on_open_change: move |next| is_open.set(next),
            media: photo(COAST, COAST_ALT, "A scenic coastline. Double-click to zoom in and drag to pan."),
            has_zoom: true,
        }
    }
}
