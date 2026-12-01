use std::rc::Rc;

use astryx_dioxus::{
    Icon, IconDefaultSizeProvider, IconEntry, IconRequest, IconSize, get_extended_icon,
    register_icons,
};
use dioxus::prelude::*;

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn icon_is_decorative_by_default_and_named_only_when_meaningful() {
    let html = render(|| rsx! { Icon { icon: rsx! { svg {} } } });
    assert!(html.contains("data-size=\"md\""), "{html}");
    assert!(html.contains("1.25rem"), "{html}");
    assert!(html.contains("aria-hidden=\"true\""), "{html}");
    assert!(!html.contains("role=\"img\""), "{html}");
    let html = render(|| {
        rsx! { Icon {
            icon: rsx! { svg {} }, label: "Success", color: "var(--color-success)"
        } }
    });
    let root = html.split('>').next().expect("root");
    assert!(root.contains("role=\"img\""), "{html}");
    assert!(root.contains("aria-label=\"Success\""), "{html}");
    assert!(!root.contains("aria-hidden="), "{html}");
    assert!(root.contains("color:var(--color-success)"), "{html}");
    let html = render(|| rsx! { Icon { icon: rsx! { svg {} }, label: "  " } });
    assert!(!html.contains("role=\"img\""), "{html}");
}

#[test]
fn icon_size_precedence_is_explicit_then_nearest_provider_then_medium() {
    let html = render(|| {
        rsx! {
            IconDefaultSizeProvider { size: IconSize::Small,
                Icon { icon: rsx! { svg {} } }
                Icon { size: IconSize::Large, icon: rsx! { svg {} } }
                IconDefaultSizeProvider { size: IconSize::ExtraSmall,
                    Icon { icon: rsx! { svg {} } }
                }
                Icon { icon: rsx! { svg {} } }
            }
        }
    });
    assert_eq!(html.matches("data-size=\"sm\"").count(), 2, "{html}");
    for value in [
        "data-size=\"lg\"",
        "data-size=\"xsm\"",
        "1rem",
        "1.5rem",
        "0.75rem",
    ] {
        assert!(html.contains(value), "missing {value}: {html}");
    }
}

#[test]
fn icon_renders_every_documented_semantic_name() {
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
                Icon { key: "{name}", icon: name, label: name.to_owned() }
            }
        }
    });
    assert_eq!(html.matches("<svg").count(), NAMES.len(), "{html}");
    for name in NAMES {
        assert!(html.contains(&format!("aria-label=\"{name}\"")), "{html}");
    }
}

#[test]
fn named_icons_render_registered_glyphs_and_omit_unknown_or_empty_entries() {
    register_icons([
        (
            "icon-test:custom".into(),
            IconEntry::Renderer(Rc::new(|request| {
                rsx! { svg { "data-request-size": request.size.as_str() } }
            })),
        ),
        (
            "icon-test:empty".into(),
            IconEntry::Renderer(Rc::new(|_| VNode::empty())),
        ),
    ])
    .expect("valid registration");
    let html = render(|| {
        rsx! {
            IconDefaultSizeProvider { size: IconSize::Small,
                Icon { icon: "icon-test:custom".to_owned(), label: "Custom glyph" }
                Icon { icon: "icon-test:empty", label: "Suppressed glyph" }
                Icon { icon: "icon-test:unknown", label: "Unknown glyph" }
            }
        }
    });
    assert_eq!(html.matches("<svg").count(), 1, "{html}");
    assert_eq!(html.matches("class=\"astryx-icon ").count(), 1, "{html}");
    assert!(html.contains("data-request-size=\"sm\""), "{html}");
    assert!(html.contains("aria-label=\"Custom glyph\""), "{html}");
    assert!(!html.contains("Suppressed glyph"), "{html}");
    assert!(!html.contains("Unknown glyph"), "{html}");
}

#[test]
fn bootstrap_factories_can_make_artwork_on_another_thread() {
    fn glyph(request: IconRequest) -> Element {
        rsx! { svg { "data-request-size": request.size.as_str() } }
    }

    let factory: fn(IconRequest) -> Element = glyph;
    IconEntry::register_factories([("icon-test:cross-thread".into(), factory)])
        .expect("valid factory registration");
    let html = std::thread::spawn(|| {
        render(|| {
            rsx! {
                IconDefaultSizeProvider { size: IconSize::Small,
                    Icon { icon: "icon-test:cross-thread", size: IconSize::Large }
                    {get_extended_icon("icon-test:cross-thread", VNode::empty())}
                }
            }
        })
    })
    .join()
    .expect("render worker finished");
    assert!(html.contains("data-request-size=\"lg\""), "{html}");
    assert!(html.contains("data-request-size=\"md\""), "{html}");
}

#[test]
fn named_icons_compose_size_color_class_and_caller_styles() {
    let html = render(|| {
        rsx! {
            button { "aria-label": "Find items",
                Icon {
                    icon: "search",
                    class: "custom-class",
                    xstyle: "opacity:0.5",
                    style: "opacity:0.75",
                    color: "tertiary",
                    label: "",
                }
            }
        }
    });
    assert!(html.contains("astryx-icon custom-class"), "{html}");
    assert!(html.contains("width:var(--_icon-width, 1.25rem)"), "{html}");
    assert!(
        html.contains("color:var(--color-icon-secondary);opacity:0.5;opacity:0.75"),
        "{html}"
    );
    assert!(html.contains("aria-hidden=\"true\""), "{html}");
    assert_eq!(html.matches("aria-label=").count(), 1, "{html}");
    assert!(!html.contains("role=\"img\""), "{html}");
}
