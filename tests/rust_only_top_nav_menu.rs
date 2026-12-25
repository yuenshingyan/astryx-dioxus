use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{TopNavMenu, TopNavMenuItemData};

#[test]
fn peers_have_distinct_manual_popovers_and_only_opted_in_rows_keep_open() {
    let mut dom = VirtualDom::new(|| {
        let item = |title: &str, should_keep_open| TopNavMenuItemData {
            title: title.into(),
            description: None,
            icon: None,
            href: None,
            onclick: Some(EventHandler::new(|event: MouseEvent| {
                event.prevent_default()
            })),
            should_keep_open,
        };
        rsx! {
            TopNavMenu { label: "Tools", items: vec![item("Refresh status", true)] }
            TopNavMenu { label: "Settings", items: vec![item("Reset preferences", false)] }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let mut panels = html.split("<button ").skip(1).map(|part| {
        let (trigger, rest) = part.split_once("</button>").unwrap();
        let panel = rest
            .split_once("<div ")
            .unwrap()
            .1
            .split_once('>')
            .unwrap()
            .0;
        let trigger_id = attribute(trigger, "id");
        let panel_id = attribute(panel, "id");
        assert_eq!(attribute(trigger, "aria-controls"), panel_id);
        assert_eq!(attribute(trigger, "aria-expanded"), "false");
        assert_eq!(attribute(panel, "aria-labelledby"), trigger_id);
        assert_eq!(attribute(panel, "popover"), "manual");
        assert_eq!(attribute(panel, "tabindex"), "-1");
        assert_eq!(attribute(panel, "data-open"), "false");
        assert_eq!(attribute(panel, "role"), "menu");
        (panel_id, rest)
    });
    let (tools, tools_markup) = panels.next().unwrap();
    let (settings, settings_markup) = panels.next().unwrap();
    assert!(panels.next().is_none());
    assert_ne!(tools, settings);
    assert!(tools_markup.contains("Refresh status"));
    assert!(tools_markup.contains("data-top-nav-keep-open=\"true\""));
    assert!(settings_markup.contains("Reset preferences"));
    assert!(!settings_markup.contains("data-top-nav-keep-open="));
}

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
