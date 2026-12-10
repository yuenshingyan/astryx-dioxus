use dioxus::prelude::*;

use astryx_dioxus::{
    DropdownMenu, DropdownMenuAlignment, DropdownMenuButton, DropdownMenuItem,
    DropdownMenuItemData, DropdownMenuOption, DropdownMenuPresentation, LayerPlacement,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
    tag.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("rendered attribute")
        .0
}

#[test]
fn defaults_connect_the_named_trigger_to_its_anchored_menu() {
    let html = render(|| rsx! { DropdownMenu { DropdownMenuItem { label: "Edit" } } });
    let trigger = html
        .split('<')
        .find(|tag| tag.starts_with("button "))
        .expect("trigger");
    let panel = html
        .split('<')
        .find(|tag| tag.contains("data-menu-presentation="))
        .expect("panel");

    assert!(html.contains(">Menu</span>"));
    assert!(html.contains("astryx-button__end"));
    assert_eq!(attr(trigger, "aria-expanded"), "false");
    assert_eq!(attr(trigger, "aria-haspopup"), "menu");
    assert_eq!(attr(trigger, "aria-controls"), attr(panel, "id"));
    assert_eq!(attr(panel, "aria-labelledby"), attr(trigger, "id"));
    assert_eq!(attr(panel, "role"), "menu");
    assert_eq!(attr(panel, "data-menu-presentation"), "default");
    assert_eq!(attr(panel, "data-placement"), "below");
    assert_eq!(attr(panel, "data-alignment"), "start");
}

#[test]
fn explicit_popover_preserves_icon_only_name_without_chevron() {
    let html = render(|| {
        rsx! {
            DropdownMenu {
                button: DropdownMenuButton { label: "More actions".into(), is_icon_only: true,
                    icon: Some(rsx! { span { "⋯" } }), ..DropdownMenuButton::default()
                },
                has_chevron: false,
                placement: LayerPlacement::Start, alignment: DropdownMenuAlignment::End,
                presentation: DropdownMenuPresentation::Popover,
                menu_width: "fit-content".to_owned(), menu_max_height: 512,
                DropdownMenuItem { label: "Edit" }
            }
        }
    });
    for attribute in [
        "aria-label=\"More actions\"",
        "data-icon-only=\"true\"",
        "data-menu-presentation=\"popover\"",
        "data-placement=\"start\"",
        "data-alignment=\"end\"",
        "data-menu-width=\"fit-content\"",
        "data-menu-max-height=\"512px\"",
    ] {
        assert!(html.contains(attribute), "missing {attribute}");
    }
    assert!(!html.contains("astryx-dropdown-menu__trigger-icons"));
    assert!(!html.contains(">More actions</span>"));
}

#[test]
fn sheet_data_keeps_submenu_identity_and_exposes_dialog_disclosure() {
    let html = render(|| {
        let branch = DropdownMenuItemData {
            id: Some("manage-actions".into()),
            items: Some(vec![DropdownMenuOption::Item(DropdownMenuItemData::new(
                "Archive",
            ))]),
            ..DropdownMenuItemData::new("Manage")
        };
        let leaf = DropdownMenuItemData {
            items: Some(Vec::new()),
            ..DropdownMenuItemData::new("Rename")
        };
        rsx! {
            DropdownMenu { label: "Actions",
                items: vec![DropdownMenuOption::Item(branch), DropdownMenuOption::Item(leaf)],
                presentation: DropdownMenuPresentation::BottomSheet, is_menu_open: true,
            }
        }
    });
    let dialog = html
        .split('<')
        .find(|tag| tag.contains("data-menu-presentation=\"sheet\""))
        .expect("sheet");
    let trigger = html
        .split('<')
        .find(|tag| tag.starts_with("button "))
        .expect("trigger");
    let branch = html
        .split('<')
        .find(|tag| tag.contains("data-dropdown-sub-menu-trigger="))
        .expect("branch");
    assert_eq!(attr(trigger, "aria-expanded"), "true");
    assert_eq!(attr(trigger, "aria-haspopup"), "dialog");
    assert_eq!(attr(trigger, "aria-controls"), attr(dialog, "id"));
    assert_eq!(attr(dialog, "role"), "dialog");
    assert_eq!(attr(dialog, "aria-modal"), "true");
    assert_eq!(attr(dialog, "aria-labelledby"), attr(trigger, "id"));
    let menu = html
        .split('<')
        .find(|tag| tag.contains("role=\"menu\""))
        .expect("named menu inside sheet");
    assert_eq!(attr(menu, "aria-labelledby"), attr(trigger, "id"));
    assert_eq!(attr(dialog, "data-menu-list"), attr(menu, "id"));
    assert_eq!(attr(branch, "id"), "manage-actions");
    assert_eq!(html.matches("data-dropdown-sub-menu-trigger=").count(), 1);
    assert!(html.contains("data-dropdown-back"));
    assert!(html.contains(">Archive<"));
    assert!(html.contains(">Rename<"));
}

#[test]
fn adaptive_data_publishes_policy_and_nested_back_rows_without_forcing_a_surface() {
    let html = render(|| {
        let child = DropdownMenuItemData {
            id: Some("adaptive-favorites".into()),
            items: Some(vec![DropdownMenuOption::Item(DropdownMenuItemData::new(
                "Pin project",
            ))]),
            ..DropdownMenuItemData::new("Favorites")
        };
        let parent = DropdownMenuItemData {
            id: Some("adaptive-projects".into()),
            items: Some(vec![DropdownMenuOption::Item(child)]),
            ..DropdownMenuItemData::new("Projects")
        };
        rsx! {
            DropdownMenu { label: "Workspace", presentation: DropdownMenuPresentation::Adaptive,
                items: vec![DropdownMenuOption::Item(parent)],
            }
        }
    });
    let trigger = html
        .split('<')
        .find(|tag| tag.starts_with("button "))
        .expect("trigger");
    let surface = html
        .split('<')
        .find(|tag| tag.contains("data-menu-presentation="))
        .expect("adaptive surface");
    assert_eq!(attr(surface, "data-menu-presentation"), "adaptive");
    assert_eq!(attr(trigger, "aria-expanded"), "false");
    assert_eq!(attr(trigger, "aria-haspopup"), "menu");
    assert_eq!(attr(surface, "aria-labelledby"), attr(trigger, "id"));
    assert!(!surface.contains("data-menu-sheet"));
    let menu = html
        .split('<')
        .find(|tag| tag.contains("role=\"menu\""))
        .expect("root menu");
    assert_eq!(attr(trigger, "aria-controls"), attr(menu, "id"));
    assert_eq!(html.matches("data-dropdown-back=").count(), 2);
    assert_eq!(
        html.matches("data-dropdown-sub-menu=\"adaptive\"").count(),
        2
    );
    for id in ["adaptive-projects", "adaptive-favorites"] {
        let branch = html
            .split('<')
            .find(|tag| tag.contains(&format!("id=\"{id}\"")))
            .expect("stable nested branch");
        assert_eq!(attr(branch, "aria-haspopup"), "menu");
        assert_eq!(attr(branch, "aria-expanded"), "false");
        let child_id = attr(branch, "aria-controls");
        assert!(html.contains(&format!("id=\"{child_id}\"")));
    }
    assert!(html.contains(">Pin project<"));
}
