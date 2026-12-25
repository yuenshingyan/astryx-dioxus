use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ImageMode, ImageSampleRegion, UseImageModeOptions, use_image_mode};

#[test]
fn invalid_sampling_options_preserve_the_callers_overlay_fallback_on_the_server() {
    fn app() -> Element {
        let source = Some("/photo.png");
        let invalid_region = use_image_mode(
            source,
            UseImageModeOptions {
                region: Some(ImageSampleRegion {
                    x: 0.75,
                    y: 0.0,
                    width: 0.5,
                    height: 0.5,
                }),
                fallback: Some(ImageMode::Light),
                ..UseImageModeOptions::default()
            },
        );
        let invalid_threshold = use_image_mode(
            source,
            UseImageModeOptions {
                threshold: f64::NAN,
                fallback: Some(ImageMode::Dark),
                ..UseImageModeOptions::default()
            },
        );
        rsx! { p { "{invalid_region:?}, {invalid_threshold:?}" } }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(render(&dom), "<p>Some(Light), Some(Dark)</p>");
}
