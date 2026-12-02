use std::rc::Rc;

use astryx_dioxus::{Icon, IconDefaultSizeProvider, IconEntry, IconSize, register_icons, use_icon};
use dioxus::prelude::*;

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn RawGlyph(name: &'static str) -> Element {
    use_icon(name)
}

#[test]
fn semantic_names_return_decorative_current_color_svg_without_an_icon_wrapper() {
    const NAMES: [&str; 29] = [
        "close",
        "chevronDown",
        "chevronLeft",
        "chevronRight",
        "chevronsLeft",
        "chevronsRight",
        "check",
        "success",
        "error",
        "warning",
        "info",
        "calendar",
        "clock",
        "externalLink",
        "menu",
        "moreHorizontal",
        "search",
        "upload",
        "arrowUp",
        "arrowDown",
        "arrowsUpDown",
        "funnel",
        "eyeSlash",
        "viewColumns",
        "copy",
        "checkDouble",
        "wrench",
        "stop",
        "microphone",
    ];
    let html = render(|| {
        rsx! {
            for name in NAMES {
                RawGlyph { key: "{name}", name }
            }
        }
    });
    let glyphs: Vec<_> = html.match_indices("<svg").collect();
    assert_eq!(glyphs.len(), NAMES.len(), "{html}");
    for ((start, _), name) in glyphs.into_iter().zip(NAMES) {
        let opening_tag = html[start..].split('>').next().expect("SVG opening tag");
        for attr in ["width=\"1em\"", "height=\"1em\"", "aria-hidden=\"true\""] {
            assert!(opening_tag.contains(attr), "{name}: {opening_tag}");
        }
        assert!(
            opening_tag.contains("fill=\"currentColor\"")
                || opening_tag.contains("stroke=\"currentColor\""),
            "{name}: {opening_tag}"
        );
    }
    assert!(!html.contains("<span"), "{html}");
}

#[test]
fn open_keys_and_semantic_overrides_return_raw_nodes_or_intentionally_nothing() {
    // Isolate changes to the UI-thread registry from the built-in catalog test.
    let html = std::thread::spawn(|| {
        let built_in_success = render(|| use_icon("success"));
        assert!(built_in_success.contains("<path"), "{built_in_success}");
        let empty = render(VNode::empty);
        assert_eq!(render(|| use_icon("richtext:bold")), empty);
        assert_eq!(render(|| use_icon("app:unregistered")), empty);

        register_icons([
            (
                "richtext:bold".into(),
                IconEntry::Renderer(Rc::new(|request| {
                    assert_eq!(request.variant, None);
                    rsx! { svg { "data-request-size": request.size.as_str() } }
                })),
            ),
            (
                "app:custom:status".into(),
                IconEntry::Node(rsx! { svg { "data-custom-status": "registered" } }),
            ),
            (
                "success".into(),
                IconEntry::Node(rsx! { svg { "data-success": "override" } }),
            ),
            (
                "warning".into(),
                IconEntry::Renderer(Rc::new(|request| {
                    assert_eq!(request.size, IconSize::Medium);
                    assert_eq!(request.variant, None);
                    VNode::empty()
                })),
            ),
        ])
        .expect("valid icon registrations");

        let success = render(|| use_icon("success"));
        assert!(success.contains("data-success=\"override\""), "{success}");
        assert!(!success.contains("<path"), "{success}");
        assert_eq!(render(|| use_icon("warning")), empty);
        assert_eq!(render(|| use_icon("app:unregistered")), empty);

        render(|| {
            rsx! {
                IconDefaultSizeProvider { size: IconSize::Small,
                    RawGlyph { name: "richtext:bold" }
                    RawGlyph { name: "app:custom:status" }
                    RawGlyph { name: "success" }
                    RawGlyph { name: "warning" }
                    RawGlyph { name: "app:unregistered" }
                    Icon { icon: "richtext:bold", size: IconSize::Large, color: "accent", label: "Bold" }
                }
            }
        })
    })
    .join()
    .expect("render worker finished");

    assert_eq!(html.matches("<svg").count(), 4, "{html}");
    assert_eq!(html.matches("astryx-icon ").count(), 1, "{html}");
    assert!(html.contains("data-request-size=\"md\""), "{html}");
    assert!(html.contains("data-request-size=\"lg\""), "{html}");
    assert!(html.contains("data-custom-status=\"registered\""), "{html}");
    assert!(html.contains("data-success=\"override\""), "{html}");
    assert!(html.contains("aria-label=\"Bold\""), "{html}");
    assert!(html.contains("color:var(--color-accent)"), "{html}");
}
