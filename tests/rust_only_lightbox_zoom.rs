use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{LightboxItem, LightboxMediaType, LightboxWithOptions};

fn render_lightbox(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    render(&dom)
}

fn stage(html: &str) -> &str {
    html.split('<')
        .filter_map(|tag| tag.split_once('>').map(|(opening, _)| opening))
        .find(|opening| opening.contains("class=\"astryx-lightbox__stage\""))
        .expect("lightbox stage")
}

fn attribute<'a>(opening: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = opening.split_once(&format!(" {name}=\""))?;
    rest.split_once('"').map(|(value, _)| value)
}

#[test]
fn zoomable_image_exposes_a_named_keyboard_surface_before_mount() {
    let html = render_lightbox(|| {
        rsx! {
            LightboxWithOptions {
                is_open: true,
                on_open_change: |_| {},
                media: LightboxItem::image("/coast.png", "Rocky shoreline"),
                has_zoom: true,
            }
        }
    });
    let stage = stage(&html);
    assert_eq!(attribute(stage, "role"), Some("button"));
    assert_eq!(attribute(stage, "tabindex"), Some("0"));
    assert_eq!(
        attribute(stage, "aria-label"),
        Some("Rocky shoreline — Toggle image zoom")
    );
    assert_eq!(attribute(stage, "data-zoom"), Some("true"));
}

#[test]
fn video_keeps_its_native_control_surface_without_an_image_zoom_button() {
    let html = render_lightbox(|| {
        let media = LightboxItem {
            media_type: LightboxMediaType::Video,
            ..LightboxItem::image("/water.mp4", "Moving water")
        };
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {}, media, has_zoom: true }
        }
    });
    let stage = stage(&html);
    assert_eq!(attribute(stage, "data-zoom"), Some("false"));
    for name in ["role", "tabindex", "aria-label", "aria-pressed"] {
        assert_eq!(attribute(stage, name), None, "unexpected {name}: {stage}");
    }
    let video = html.split_once("<video").expect("native video").1;
    let opening = video.split_once('>').expect("opening video tag").0;
    assert!(opening.contains(" controls"), "{opening}");
    assert_eq!(attribute(opening, "aria-label"), Some("Moving water"));
}

#[test]
fn gallery_distinguishes_adjacent_slides_even_when_they_share_a_source_url() {
    fn gallery() -> [LightboxItem; 2] {
        [
            LightboxItem::image("/coast.png", "First view"),
            LightboxItem::image("/coast.png", "Second view"),
        ]
    }

    let first = render_lightbox(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {}, media: gallery(), has_zoom: true }
        }
    });
    let second = render_lightbox(|| {
        rsx! {
            LightboxWithOptions {
                is_open: true, on_open_change: |_| {}, media: gallery(), index: 1usize, has_zoom: true,
            }
        }
    });
    assert!(first.contains("alt=\"First view\""), "{first}");
    assert!(second.contains("alt=\"Second view\""), "{second}");
    let first_key = attribute(stage(&first), "data-media-key").expect("first slide identity");
    let second_key = attribute(stage(&second), "data-media-key").expect("second slide identity");
    assert_ne!(first_key, second_key);
}
