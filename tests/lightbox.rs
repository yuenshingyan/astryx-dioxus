use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Lightbox, LightboxItem, LightboxMedia, LightboxMediaType, LightboxWithOptions,
};

#[test]
fn caption_starts_clamped_and_describes_the_viewer_before_measurement() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Lightbox { is_open: true, on_open_change: |_| {},
                media: LightboxMedia {
                    src: "/coast.png".into(),
                    alt: "Coastal shoreline".into(),
                    caption: Some(rsx! { "Waves roll past the " em { "headland" } "." }),
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let caption_id = html
        .split_once("aria-describedby=\"")
        .and_then(|(_, rest)| rest.split('"').next())
        .expect("caption description ID");
    for expected in [
        format!("id=\"{caption_id}\""),
        format!("aria-controls=\"{caption_id}\""),
        "aria-expanded=\"false\"".into(),
        "type=\"button\"".into(),
        "astryx-lightbox__caption-action\" hidden".into(),
        "-webkit-line-clamp:2".into(),
        "<em>headland</em>".into(),
        "alt=\"Coastal shoreline\"".into(),
    ] {
        assert!(html.contains(&expected), "missing {expected}: {html}");
    }
}

#[test]
fn viewer_without_caption_has_no_description_or_disclosure() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Lightbox { is_open: true, on_open_change: |_| {},
                media: LightboxMedia { src: "/coast.png".into(), alt: "Coast".into(), caption: None },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(!html.contains("aria-describedby"), "{html}");
    assert!(!html.contains("figcaption"), "{html}");
    assert!(!html.contains("aria-expanded"), "{html}");
}

fn render_viewer(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    render(&dom)
}

fn gallery() -> [LightboxItem; 3] {
    [
        LightboxItem::image("/coast.png", "Coast"),
        LightboxItem::image("/beach.png", "Beach"),
        LightboxItem::image("/headland.png", "Headland"),
    ]
}

#[test]
fn open_configured_image_renders_plain_caption_and_does_not_zoom_by_default() {
    let html = render_viewer(|| {
        let media = LightboxItem {
            caption: Some("<a href='/more'>Tide pools</a>".into()),
            ..LightboxItem::image("/coast.png", "Coast")
        };
        rsx! { LightboxWithOptions { is_open: true, on_open_change: |_| {}, media } }
    });
    assert!(html.contains("src=\"/coast.png\""), "{html}");
    assert!(html.contains("alt=\"Coast\""), "{html}");
    assert!(
        html.contains("&#60;a href=&#39;/more&#39;&#62;Tide pools&#60;/a&#62;"),
        "{html}"
    );
    assert!(!html.contains("<a "), "{html}");
    assert!(html.contains("data-zoom=\"false\""), "{html}");
    assert!(!html.contains("astryx-lightbox__navigation"), "{html}");
}

#[test]
fn gallery_uses_the_controlled_index_instead_of_its_initial_uncontrolled_index() {
    let html = render_viewer(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {},
                media: gallery(), index: 1usize, default_index: 2, has_zoom: true,
            }
        }
    });
    for expected in [
        "alt=\"Beach\"",
        "2 / 3",
        "Previous",
        "Next",
        "data-zoom=\"true\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("alt=\"Headland\""), "{html}");
}

#[test]
fn uncontrolled_gallery_starts_at_zero_or_the_supplied_default() {
    let first = render_viewer(|| {
        rsx! { LightboxWithOptions { is_open: true, on_open_change: |_| {}, media: gallery() } }
    });
    let last = render_viewer(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {},
                media: gallery(), default_index: 2,
            }
        }
    });
    assert!(
        first.contains("alt=\"Coast\"") && first.contains("1 / 3"),
        "{first}"
    );
    assert!(
        last.contains("alt=\"Headland\"") && last.contains("3 / 3"),
        "{last}"
    );
}

#[test]
fn video_retains_native_controls_even_when_zoom_is_requested() {
    fn video() -> LightboxItem {
        LightboxItem {
            media_type: LightboxMediaType::Video,
            ..LightboxItem::image("/flower.mp4", "Blooming flower")
        }
    }

    let default = render_viewer(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {}, media: video(), has_zoom: true }
        }
    });
    let autoplay = render_viewer(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {}, media: video(), has_auto_play: true }
        }
    });
    for html in [&default, &autoplay] {
        assert!(html.contains("data-zoom=\"false\""), "{html}");
        let video = html
            .split_once("<video")
            .and_then(|(_, tail)| tail.split_once('>'));
        let (attributes, _) = video.expect("native video element");
        for expected in [
            "controls",
            "src=\"/flower.mp4\"",
            "aria-label=\"Blooming flower\"",
        ] {
            assert!(attributes.contains(expected), "missing {expected}: {html}");
        }
    }
    assert!(!default.contains(" autoplay"), "{default}");
    assert!(autoplay.contains(" autoplay"), "{autoplay}");
}

#[test]
fn single_item_array_and_empty_gallery_do_not_render_navigation() {
    let single = render_viewer(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {},
                media: [LightboxItem::image("/coast.png", "Coast")],
            }
        }
    });
    let empty = render_viewer(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {},
                media: Vec::<LightboxItem>::new(),
            }
        }
    });
    assert!(single.contains("alt=\"Coast\""), "{single}");
    assert!(!single.contains("astryx-lightbox__navigation"), "{single}");
    assert!(!single.contains("figcaption"), "{single}");
    assert!(!empty.contains("<img"), "{empty}");
    assert!(!empty.contains("astryx-lightbox__navigation"), "{empty}");
}

#[test]
fn autoplay_option_does_not_turn_an_image_into_a_video() {
    assert_eq!(LightboxMediaType::default(), LightboxMediaType::Image);
    let html = render_viewer(|| {
        rsx! {
            LightboxWithOptions { is_open: true, on_open_change: |_| {},
                media: LightboxItem::image("/coast.png", "Coast"),
                has_auto_play: true, has_zoom: true,
            }
        }
    });
    assert!(html.contains("<img"), "{html}");
    assert!(html.contains("data-zoom=\"true\""), "{html}");
    assert!(!html.contains("<video"), "{html}");
    assert!(!html.contains(" autoplay"), "{html}");
}

#[test]
fn closed_configured_viewer_does_not_mount_media() {
    let html = render_viewer(|| {
        rsx! { LightboxWithOptions { is_open: false, on_open_change: |_| {}, media: gallery() } }
    });
    assert!(!html.contains("<img"), "{html}");
    assert!(!html.contains("astryx-lightbox__navigation"), "{html}");
}
