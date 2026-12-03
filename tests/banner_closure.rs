use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Banner, BannerStatus, Icon, IconSize};

fn render_element(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(|element: Element| element, element);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn each_builtin_status_uses_its_named_icon_without_live_semantics() {
    for (status, name) in [
        (BannerStatus::INFO, "info"),
        (BannerStatus::WARNING, "warning"),
        (BannerStatus::ERROR, "error"),
        (BannerStatus::SUCCESS, "success"),
    ] {
        let html = render_element(rsx! { Banner { status, title: "Notice" } });
        let expected = render_element(rsx! { Icon { icon: name, size: IconSize::Medium } });
        let svg = |markup: &str| {
            let start = markup.find("<svg").expect("status SVG");
            let end = markup[start..].find("</svg>").expect("SVG end") + start + 6;
            markup[start..end].to_owned()
        };
        assert_eq!(svg(&html), svg(&expected), "{name}");
        assert!(html.contains(&format!("data-status=\"{name}\"")), "{html}");
        for absent in ["role=", "aria-live=", "astryx-banner-dismiss"] {
            assert!(!html.contains(absent), "{name}: {html}");
        }
    }
}

#[test]
fn rich_slots_override_icon_and_keep_supporting_children_after_header() {
    let html = render_element(rsx! {
        Banner {
            status: BannerStatus::ERROR,
            title_content: rsx! { strong { "Rich title" } },
            description: rsx! { em { "Description" } },
            icon: rsx! { span { id: "custom-icon", "Custom glyph" } },
            end_content: rsx! { button { "Retry" } },
            is_dismissable: true,
            dismiss_label: "Hide rich notice",
            collapsible: false,
            p { "Supporting details" }
        }
    });
    assert!(html.contains("<strong>Rich title</strong>"), "{html}");
    assert!(html.contains("<em>Description</em>"), "{html}");
    let (header, content) = html.split_once("astryx-banner-content").expect("content");
    let (icon, message) = header.split_once("astryx-banner-message").expect("message");
    assert!(icon.contains("id=\"custom-icon\""), "{html}");
    assert!(
        !icon.contains("<svg"),
        "default icon must be replaced: {html}"
    );
    let (message, actions) = message
        .split_once("astryx-banner-actions")
        .expect("actions");
    assert!(message.contains("Rich title") && message.contains("Description"));
    assert!(actions.contains(">Retry</button>"), "{html}");
    assert!(
        actions.contains("aria-label=\"Hide rich notice\""),
        "{html}"
    );
    assert!(!header.contains("Supporting details"), "{html}");
    assert!(content.contains("Supporting details"), "{html}");
}

#[test]
fn dismissable_string_title_defaults_to_titled_accessible_name() {
    let html = render_element(rsx! {
        Banner { status: BannerStatus::SUCCESS, title: "Saved", is_dismissable: true }
    });
    assert!(html.contains("aria-label=\"Dismiss Saved\""), "{html}");
    assert!(html.contains("astryx-banner-dismiss"), "{html}");
}
