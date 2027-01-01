use dioxus::prelude::*;

use astryx_dioxus::{
    Button, Grid, GridColumns, Lightbox, LightboxItem, LightboxMedia, LightboxMediaType,
    LightboxTriggerProps, LightboxWithOptions, SizeValue, SpacingStep, Thumbnail,
    UseLightboxOptions, use_lightbox,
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
            h3 { "Lightbox — State ownership" }
            LightboxStateOwnership {}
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

#[component]
fn LightboxHookUsage() -> Element {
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
    let gallery = use_lightbox(UseLightboxOptions::new(photos.clone()));
    let viewer = gallery.element.clone();
    let first = photos[0].clone();
    rsx! {
        div { id: "use-lightbox-default-trigger",
            GalleryImage { item: first, trigger: gallery.trigger_props(),
                is_expanded: gallery.is_open && gallery.index == 0,
            }
        }
        Grid { id: "lightbox-hook-grid", columns: GridColumns::Fixed(3), gap: SpacingStep::Two,
            width: SizeValue::from(304), max_width: SizeValue::from("100%"),
            for (i, item) in photos.into_iter().enumerate() {
                GalleryImage { key: "{item.alt}", item, trigger: gallery.get_trigger_props(i),
                    is_expanded: gallery.is_open && gallery.index == i,
                }
            }
        }
        Button { id: "use-lightbox-open-default", label: "Open gallery at start",
            onclick: { let gallery = gallery.clone(); move |_| gallery.open(None) },
        }
        Button { id: "use-lightbox-close", label: "Close gallery",
            onclick: move |_| gallery.close(),
        }
        {viewer}
    }
}

#[component]
fn GalleryImage(item: LightboxItem, trigger: LightboxTriggerProps, is_expanded: bool) -> Element {
    rsx! {
        img { src: item.src, alt: item.alt, width: 96, height: 96,
            style: "max-width:100%;object-fit:cover;cursor:pointer",
            role: trigger.role, tabindex: trigger.tab_index,
            "aria-haspopup": trigger.has_popup, "aria-expanded": is_expanded.to_string(),
            onclick: trigger.onclick, onkeydown: trigger.onkeydown,
        }
    }
}

#[component]
fn LightboxVideo() -> Element {
    let media = LightboxItem {
        src: FLOWER.to_string(),
        alt: "Flower blooming in time-lapse".into(),
        caption: Some("A flower blooming in time-lapse".into()),
        media_type: LightboxMediaType::Video,
    };
    let video = use_lightbox(UseLightboxOptions::new(media.clone()));
    let autoplay = use_lightbox(UseLightboxOptions {
        has_auto_play: true,
        has_zoom: true,
        ..UseLightboxOptions::new(media)
    });
    let video_element = video.element.clone();
    let autoplay_element = autoplay.element.clone();
    rsx! {
        Button { id: "lightbox-video-trigger", label: "Play video", onclick: move |_| video.open(None) }
        Button { id: "use-lightbox-autoplay", label: "Open autoplay video", onclick: move |_| autoplay.open(None) }
        {video_element}
        {autoplay_element}
    }
}

// Deliberately reject controlled requests until the caller accepts them, so the
// example distinguishes notification from component-owned state mutation.
#[component]
fn LightboxStateOwnership() -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_controlled = use_signal(|| true);
    let mut index = use_signal(|| 1usize);
    let mut requested_index = use_signal(|| None::<usize>);
    let mut close_requests = use_signal(|| 0usize);
    let mut has_zoom = use_signal(|| false);
    let items = [
        photo(
            BACKPACK,
            "Ownership backpack",
            "<strong>Plain caption</strong>",
        ),
        photo(BUILDING, "Ownership building", "Building"),
        photo(COAST, "Ownership coast", "Coast"),
    ];
    rsx! {
        div { id: "lightbox-state-ownership",
            Button { id: "lightbox-controlled-open", label: "Open caller-controlled gallery",
                onclick: move |_| { is_controlled.set(true); is_open.set(true); },
            }
            Button { id: "lightbox-uncontrolled-open", label: "Open locally managed gallery",
                onclick: move |_| { is_controlled.set(false); is_open.set(true); },
            }
            output { id: "lightbox-requested-index", "{requested_index():?}" }
            output { id: "lightbox-close-requests", "{close_requests}" }
            Button { id:"lightbox-ownership-toggle-zoom",label:"Toggle zoom availability",
                onclick:move |_|has_zoom.toggle(),
            }
            Button { id: "lightbox-accept-index", label: "Accept requested index",
                onclick: move |_| { if let Some(next) = requested_index() { index.set(next); } },
            }
            Button { id: "lightbox-accept-close", label: "Accept close request",
                onclick: move |_| is_open.set(false),
            }
            if is_open() {
                LightboxWithOptions { is_open: is_open(),
                    on_open_change: move |next: bool| { if !next { close_requests += 1; } },
                    media: items,
                    has_zoom:has_zoom(),
                    index: if is_controlled() { Some(index()) } else { None },
                    default_index: 1,
                    on_index_change: move |next| requested_index.set(Some(next)),
                }
            }
        }
    }
}

#[component]
fn LightboxZoom() -> Element {
    let zoom = use_lightbox(UseLightboxOptions {
        has_zoom: true,
        ..UseLightboxOptions::new(photo(
            COAST,
            COAST_ALT,
            "A scenic coastline. Double-click to zoom in and drag to pan.",
        ))
    });
    let viewer = zoom.element.clone();
    rsx! {
        Thumbnail { id: "lightbox-zoom-thumbnail", src: COAST.to_string(), alt: COAST_ALT.to_owned(),
            on_click: move |_| zoom.open(None),
        }
        {viewer}
    }
}
