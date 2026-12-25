use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{TopNavMegaMenu, TopNavRenderMode, TopNavRenderProvider};

fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    let marker = format!("{name}=");
    let value = tag
        .strip_prefix(&marker)
        .or_else(|| {
            tag.split_once(&format!(" {marker}"))
                .map(|(_, value)| value)
        })
        .unwrap_or_else(|| panic!("missing {name} in {tag}"));
    if let Some(value) = value.strip_prefix('"') {
        value.split_once('"').expect("closed attribute quote").0
    } else {
        value
            .split_ascii_whitespace()
            .next()
            .expect("attribute value")
    }
}

#[test]
fn desktop_popover_preserves_hover_delays_and_labelled_trigger() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNavMegaMenu { label: "Products", items: rsx! { a { href: "#widgets", "Widgets" } } }
            TopNavMegaMenu { label: "Resources", delay: 0, hide_delay: u32::MAX }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let triggers: Vec<_> = html
        .split('>')
        .filter(|tag| tag.contains("class=\"astryx-top-nav-mega-menu__trigger\""))
        .collect();
    let panels: Vec<_> = html
        .split('>')
        .filter(|tag| tag.contains("class=\"astryx-top-nav-mega-menu\""))
        .collect();
    assert_eq!(triggers.len(), 2, "{html}");
    assert_eq!(panels.len(), 2, "{html}");
    assert_ne!(attribute(panels[0], "id"), attribute(panels[1], "id"));
    for (trigger, panel) in triggers.into_iter().zip(&panels) {
        let panel_id = attribute(panel, "id");
        let trigger_id = attribute(trigger, "id");
        assert!(trigger.starts_with("<button "), "{trigger}");
        assert_eq!(attribute(trigger, "type"), "button");
        assert_eq!(attribute(trigger, "aria-expanded"), "false");
        assert_eq!(attribute(trigger, "aria-controls"), panel_id);
        assert_eq!(trigger_id, format!("{panel_id}-trigger"));
        assert_eq!(attribute(panel, "aria-labelledby"), trigger_id);
        assert_eq!(attribute(panel, "popover"), "manual");
        assert_eq!(attribute(panel, "tabindex"), "-1");
    }
    assert_eq!(attribute(panels[0], "data-show-delay"), "150");
    assert_eq!(attribute(panels[0], "data-hide-delay"), "250");
    assert_eq!(attribute(panels[1], "data-show-delay"), "0");
    assert_eq!(
        attribute(panels[1], "data-hide-delay"),
        i32::MAX.to_string()
    );
    assert!(html.contains("href=\"#widgets\""), "{html}");
}

#[test]
fn drawer_and_mobile_bar_do_not_render_desktop_hover_popovers() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNavRenderProvider { mode: TopNavRenderMode::Drawer,
                TopNavMegaMenu { label: "Drawer navigation" }
            }
            TopNavRenderProvider { mode: TopNavRenderMode::MobileBar,
                TopNavMegaMenu { label: "Hidden mobile navigation" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Drawer navigation"), "{html}");
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(!html.contains("Hidden mobile navigation"), "{html}");
    assert!(!html.contains("popover="), "{html}");
    assert!(!html.contains("data-show-delay="), "{html}");
    assert!(!html.contains("data-hide-delay="), "{html}");
}
