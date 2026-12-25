use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{LongPressPoint, UseLongPressOptions, use_long_press};

#[test]
fn the_hook_binds_only_a_mount_event_and_preserves_server_rendered_controls() {
    fn app(is_disabled: bool) -> Element {
        let report = use_callback(|_: LongPressPoint| {
            panic!("server rendering cannot report a DOM hold");
        });
        let press = use_long_press(UseLongPressOptions {
            disabled: is_disabled,
            delay_ms: 150,
            move_cancel_px: 5.0,
            ..UseLongPressOptions::new(report)
        });
        let attributes = press.attributes();
        assert_eq!(attributes.len(), 1);
        assert_eq!(attributes[0].name, "onmounted");
        rsx! {
            div {
                p { id: "note", ..attributes, "Note" }
                button { r#type: "button", onclick: |_| (), "Show note details" }
            }
        }
    }

    for is_disabled in [false, true] {
        let mut dom = VirtualDom::new_with_props(app, is_disabled);
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains("<p id=\"note\">Note</p>"), "{html}");
        assert!(
            html.contains("<button type=\"button\">Show note details</button>"),
            "{html}"
        );
    }
}
