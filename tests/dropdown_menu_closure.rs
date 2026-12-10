use dioxus::prelude::*;

use astryx_dioxus::{
    DropdownMenu, DropdownMenuItem, DropdownMenuItemData, DropdownMenuItemTarget,
    DropdownMenuOption,
};

fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
    tag.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("rendered attribute")
        .0
}

fn regions((has_header, has_footer): (bool, bool)) -> Element {
    let header = has_header.then(|| rsx! { input { id: "header-filter", r#type: "search" } });
    let footer = has_footer.then(|| rsx! { button { id: "footer-create", "Create" } });
    rsx! {
        DropdownMenu { label: "Actions", header, footer,
            DropdownMenuItem { label: "Edit" }
        }
    }
}

#[test]
fn either_region_creates_a_named_modal_with_a_separate_menu() {
    for configuration in [(true, false), (false, true), (true, true)] {
        let mut dom = VirtualDom::new_with_props(regions, configuration);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let tags = html.split('<').collect::<Vec<_>>();
        let trigger = tags
            .iter()
            .find(|tag| tag.starts_with("button "))
            .expect("trigger");
        let dialog = tags
            .iter()
            .find(|tag| tag.contains("role=\"dialog\""))
            .expect("dialog");
        let menu = tags
            .iter()
            .find(|tag| tag.contains("role=\"menu\""))
            .expect("menu");
        assert_eq!(attr(trigger, "aria-haspopup"), "dialog");
        assert_eq!(attr(trigger, "aria-controls"), attr(dialog, "id"));
        assert_eq!(attr(dialog, "aria-modal"), "true");
        assert_eq!(attr(dialog, "aria-labelledby"), attr(trigger, "id"));
        assert_eq!(attr(menu, "aria-labelledby"), attr(trigger, "id"));
        assert_eq!(attr(dialog, "data-menu-list"), attr(menu, "id"));
        assert_ne!(attr(dialog, "id"), attr(menu, "id"));
        assert_eq!(html.matches("role=\"menuitem\"").count(), 1);
        let menu_position = html.find("role=\"menu\"").expect("menu position");
        assert_eq!(html.contains("id=\"header-filter\""), configuration.0);
        assert_eq!(html.contains("id=\"footer-create\""), configuration.1);
        if configuration.0 {
            assert!(html.find("data-menu-region=\"header\"").expect("header") < menu_position);
        }
        if configuration.1 {
            assert!(html.find("data-menu-region=\"footer\"").expect("footer") > menu_position);
        }
    }
}

fn destinations() -> Element {
    let destination = DropdownMenuItemData {
        href: Some("/reports".into()),
        target: DropdownMenuItemTarget::NewTab,
        rel: Some("external NoOpener opener".into()),
        ..DropdownMenuItemData::new("Reports")
    };
    rsx! { DropdownMenu { label: "Destinations", items: vec![DropdownMenuOption::Item(destination)] } }
}

#[test]
fn data_destinations_render_real_anchors_with_safe_target_and_rel() {
    let mut dom = VirtualDom::new(destinations);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let row = html
        .split('<')
        .find(|tag| tag.contains("role=\"menuitem\""))
        .expect("row");
    assert!(row.starts_with("a "));
    assert_eq!(attr(row, "href"), "/reports");
    assert_eq!(attr(row, "target"), "_blank");
    assert_eq!(attr(row, "rel"), "external noopener noreferrer");
    assert_eq!(attr(row, "tabindex"), "-1");
    assert_eq!(html.matches("role=\"menuitem\"").count(), 1);
}
