use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ImageMode, ImageSampleRegion, UseImageModeOptions, use_image_mode};

#[test]
fn defaults_to_the_full_image_midpoint_and_no_fallback() {
    let options = UseImageModeOptions::default();
    assert_eq!(options.region, None);
    assert_eq!(options.threshold, 0.5);
    assert_eq!(options.fallback, None);
}

#[test]
fn server_render_uses_fallback_with_or_without_a_source() {
    fn app() -> Element {
        let defaults = UseImageModeOptions::default();
        let dark = UseImageModeOptions {
            fallback: Some(ImageMode::Dark),
            ..defaults
        };
        let light = UseImageModeOptions {
            fallback: Some(ImageMode::Light),
            ..defaults
        };
        assert_eq!(use_image_mode(None, defaults), None);
        assert_eq!(use_image_mode(Some("/light.png"), defaults), None);
        assert_eq!(use_image_mode(None, dark), Some(ImageMode::Dark));
        assert_eq!(use_image_mode(Some(""), dark), Some(ImageMode::Dark));
        assert_eq!(
            use_image_mode(Some("/dark.png"), light),
            Some(ImageMode::Light)
        );
        let mode = use_image_mode(
            Some("/dark.png"),
            UseImageModeOptions {
                region: Some(ImageSampleRegion {
                    x: 0.0,
                    y: 0.0,
                    width: 1.0,
                    height: 0.3,
                }),
                ..dark
            },
        );
        rsx! { p { "Mode: {mode:?}" } }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(render(&dom), "<p>Mode: Some(Dark)</p>");
}
