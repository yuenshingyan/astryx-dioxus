use dioxus::prelude::*;

use astryx_dioxus::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuItem, DropdownMenuItemData,
    DropdownMenuOption, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSubMenu,
    ItemLabel,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn tag_with<'a>(html: &'a str, attribute: &str) -> &'a str {
    html.split(['<', '>'])
        .find(|tag| tag.contains(attribute))
        .expect("rendered tag")
}

#[test]
fn compound_submenus_keep_optional_content_nested_and_selectable_rows() {
    let html = render(|| {
        rsx! {
            DropdownMenu { label: "Actions",
                DropdownMenuSubMenu { id: "projects", label: "Projects",
                    description: ItemLabel::from("Workspace folders"),
                    icon: rsx! { span { "data-project-icon": "", "aria-hidden": "true", "P" } },
                    DropdownMenuSubMenu { id: "favorites", label: "Favorites",
                        DropdownMenuCheckboxItem { label: "Pinned", value: true, on_change: |_| {} }
                        DropdownMenuRadioGroup { label: "Order", value: "recent", on_change: |_| {},
                            DropdownMenuRadioItem { label: "Recent", value: "recent" }
                        }
                        DropdownMenuItem { label: "Archive" }
                    }
                }
            }
        }
    });
    assert_eq!(html.matches("data-dropdown-sub-menu-trigger=").count(), 2);
    assert!(tag_with(&html, "id=\"projects\"").contains("aria-haspopup=\"menu\""));
    assert!(tag_with(&html, "id=\"favorites\"").contains("aria-haspopup=\"menu\""));
    assert!(html.contains("data-project-icon=") && html.contains("Workspace folders"));
    assert!(tag_with(&html, "role=\"menuitemcheckbox\"").contains("aria-checked=\"true\""));
    assert!(tag_with(&html, "role=\"menuitemradio\"").contains("aria-checked=\"true\""));
    assert!(html.contains("Projects") && html.contains("Favorites") && html.contains("Archive"));
}

#[test]
fn nested_items_data_renders_submenu_rows_and_leaf_without_compound_children() {
    let html = render(|| {
        let mut favorites = DropdownMenuItemData::new("Favorites");
        favorites.id = Some("data-favorites".to_owned());
        favorites.items = Some(vec![DropdownMenuOption::Item(DropdownMenuItemData::new(
            "Archive",
        ))]);
        let mut projects = DropdownMenuItemData::new("Projects");
        projects.id = Some("data-projects".to_owned());
        projects.description = Some(ItemLabel::from("Workspace folders"));
        projects.icon = Some(rsx! { span { "data-project-icon": "", "P" } });
        projects.items = Some(vec![DropdownMenuOption::Item(favorites)]);
        rsx! {
            DropdownMenu { label: "Actions", items: vec![DropdownMenuOption::Item(projects)] }
        }
    });
    assert_eq!(html.matches("data-dropdown-sub-menu-trigger=").count(), 2);
    for id in ["data-projects", "data-favorites"] {
        let row = tag_with(&html, &format!("id=\"{id}\""));
        assert!(row.contains("role=\"menuitem\""));
        assert!(row.contains("aria-haspopup=\"menu\""));
    }
    assert!(html.contains("Workspace folders") && html.contains("data-project-icon="));
    assert!(html.contains("Projects") && html.contains("Favorites") && html.contains("Archive"));
}

#[test]
fn header_or_footer_alone_gives_a_modal_surface_named_by_its_trigger() {
    let html = render(|| {
        rsx! {
            DropdownMenu { label: "Actions",
                DropdownMenuSubMenu { id: "header-only", label: "Search",
                    header: rsx! { input { "aria-label": "Filter" } },
                    DropdownMenuItem { label: "Design" }
                }
                DropdownMenuSubMenu { id: "footer-only", label: "Manage",
                    footer: rsx! { button { "Manage labels" } },
                    DropdownMenuItem { label: "Development" }
                }
            }
        }
    });
    assert_eq!(html.matches("role=\"dialog\"").count(), 2);
    assert_eq!(html.matches("aria-modal=\"true\"").count(), 2);
    for id in ["header-only", "footer-only"] {
        let row = tag_with(&html, &format!("id=\"{id}\""));
        assert!(row.contains("aria-haspopup=\"dialog\""));
        assert!(html.split(['<', '>']).any(|tag| {
            tag.contains("role=\"dialog\"") && tag.contains(&format!("aria-labelledby=\"{id}\""))
        }));
    }
    assert_eq!(html.matches("data-sub-menu-region=\"header\"").count(), 1);
    assert_eq!(html.matches("data-sub-menu-region=\"footer\"").count(), 1);
}
