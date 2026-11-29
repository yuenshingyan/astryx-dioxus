use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ChatDensity, ChatLayout, ChatLayoutScrollAction, ChatLayoutScrollRef};

#[test]
fn empty_layout_preserves_dock_and_omits_hidden_scroll_action() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatLayout { id: "chat", density: ChatDensity::Compact, scroll_button: ChatLayoutScrollAction::Hidden,
                composer: rsx! { "Composer" }, empty_state: rsx! { "Empty transcript" },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for value in [
        "id=\"chat\"",
        "data-density=\"compact\"",
        "Empty transcript",
        "Composer",
    ] {
        assert!(html.contains(value), "missing {value}: {html}");
    }
    assert!(!html.contains("Scroll to bottom"));
}

#[test]
fn custom_action_replaces_the_default() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatLayout {
                composer: rsx! { "Composer" },
                empty_state: rsx! { "Empty transcript" },
                scroll_button: ChatLayoutScrollAction::Custom(rsx! { button { "Jump" } }),
                "Message"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Jump") && html.contains("Message"), "{html}");
    assert!(!html.contains("Empty transcript"), "{html}");
    assert!(!html.contains("Scroll to bottom"), "{html}");
}

#[test]
fn default_density_and_scroll_action_render_in_internal_mode() {
    let mut dom = VirtualDom::new(|| {
        rsx! { ChatLayout { composer: rsx! { "Composer" }, "Message" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-density=\"balanced\""), "{html}");
    assert!(html.contains("aria-label=\"Scroll to bottom\""), "{html}");
    assert!(!html.contains("data-scroll-external"), "{html}");
}

#[test]
fn external_scrolling_is_marked_for_fixed_dock_geometry() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatLayout { composer: rsx! { "Composer" }, density: ChatDensity::Spacious,
                scroll_ref: ChatLayoutScrollRef::Document,
                "Message"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-density=\"spacious\""), "{html}");
    assert!(html.contains("data-scroll-external=\"true\""), "{html}");
}
