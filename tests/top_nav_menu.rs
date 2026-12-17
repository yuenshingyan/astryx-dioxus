use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{TopNavMenu, TopNavMenuItemData};

#[test]
fn renders_named_popup_with_rich_rows_and_inert_rejected_destination() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNavMenu { label: "Tools", items: vec![
                TopNavMenuItemData {
                    title: "Analytics".into(),
                    description: Some("View engagement metrics".into()),
                    icon: Some(rsx! { svg { "aria-hidden": "true" } }),
                    href: Some("#analytics".into()),
                    onclick: None,
                    should_keep_open: false,
                },
                TopNavMenuItemData {
                    title: "Unavailable destination".into(),
                    description: None,
                    icon: None,
                    href: Some(" DaTa: text/html,Unavailable ".into()),
                    onclick: None,
                    should_keep_open: false,
                },
            ] }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let trigger_start = html.find("<button ").unwrap();
    let (trigger, popup) = html[trigger_start..].split_once("</button>").unwrap();
    let trigger_id = attribute(trigger, "id");
    let popup_id = attribute(trigger, "aria-controls");
    assert!(trigger.contains(">Tools"), "{trigger}");
    assert_eq!(attribute(trigger, "aria-haspopup"), "menu");
    assert_eq!(attribute(trigger, "aria-expanded"), "false");
    assert!(
        trigger.contains("astryx-top-nav-menu__chevron"),
        "{trigger}"
    );
    assert!(
        trigger.contains("width:1em;height:1em;font-size:inherit"),
        "{trigger}"
    );
    let popup_start = popup.find("<div ").unwrap();
    let (popup, rows) = popup[popup_start..].split_once('>').unwrap();
    assert_eq!(attribute(popup, "id"), popup_id);
    assert_eq!(attribute(popup, "aria-labelledby"), trigger_id);
    assert_eq!(attribute(popup, "role"), "menu");

    let rows: Vec<_> = rows.split("</a>").collect();
    assert_eq!(rows.len(), 3);
    let (enabled, rejected) = (rows[0], rows[1]);
    assert_eq!(attribute(enabled, "href"), "#analytics");
    assert!(enabled.contains("<svg") && enabled.contains("aria-hidden=\"true\""));
    assert!(enabled.contains("Analytics") && enabled.contains("View engagement metrics"));
    assert!(rejected.contains("Unavailable destination"));
    assert_eq!(attribute(rejected, "aria-disabled"), "true");
    assert!(!rejected.contains("href=") && !rejected.contains("<svg"));
    assert_eq!(html.matches("role=\"menuitem\"").count(), 2);
    assert_eq!(html.matches("View engagement metrics").count(), 1);
}

fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    let opening_tag = tag.split('>').next().unwrap();
    opening_tag
        .split_once(format!(" {name}=\"").as_str())
        .unwrap_or_else(|| panic!("missing {name} in {opening_tag}"))
        .1
        .split_once('"')
        .unwrap()
        .0
}
