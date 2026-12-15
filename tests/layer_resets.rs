use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Dialog, DialogVariant};

#[test]
fn dialog_modes_attach_layer_owned_resets_without_replacing_caller_classes() {
    for is_inline in [false, true] {
        for variant in [DialogVariant::Standard, DialogVariant::Fullscreen] {
            let mut dom = VirtualDom::new_with_props(
                |(is_inline, variant): (bool, DialogVariant)| {
                    rsx! {
                        Dialog {
                            is_open: true,
                            is_inline,
                            variant,
                            label: "Reset contract",
                            class: "caller-reset",
                            on_open_change: |_| {},
                            "Caller content"
                        }
                    }
                },
                (is_inline, variant),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            assert!(
                html.contains("class=\"astryx-dialog caller-reset astryx-layer-text-reset astryx-layer-structure-reset\""),
                "{html}"
            );
            assert!(html.contains("Caller content"), "{html}");
            assert_eq!(html.contains("<dialog "), !is_inline, "{html}");
            assert_eq!(
                html.contains("data-astryx-dialog-owner"),
                !is_inline,
                "{html}"
            );
        }
    }
}
