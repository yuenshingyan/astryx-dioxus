use dioxus::prelude::*;

use astryx_dioxus::{
    ContextMenu, DropdownMenu, DropdownMenuItem, DropdownMenuSubMenu,
    DropdownMenuSubMenuPresentation,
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

fn numeric_attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    // Dioxus SSR serializes integers as valid unquoted HTML attributes.
    tag.split_ascii_whitespace()
        .filter_map(|token| token.split_once('='))
        .find_map(|(key, value)| (key == name).then(|| value.trim_matches('"')))
}

#[test]
fn default_submenu_discloses_a_collapsed_menu_with_hover_delays() {
    let html = render(|| {
        rsx! {
            DropdownMenu { label: "Actions",
                DropdownMenuSubMenu { label: "Move to",
                    DropdownMenuItem { label: "Archive" }
                }
            }
        }
    });
    let row = tag_with(&html, "data-dropdown-sub-menu-trigger=");
    assert!(row.contains("aria-haspopup=\"menu\""));
    assert!(row.contains("aria-expanded=\"false\""));
    assert!(!row.contains("aria-disabled=") && !row.contains("aria-busy="));
    assert!(html.contains("astryx-dropdown-sub-menu__chevron"));
    let menu = tag_with(&html, "data-dropdown-sub-menu=\"adaptive\"");
    assert_eq!(numeric_attribute(menu, "data-sub-menu-delay"), Some("150"));
    assert_eq!(
        numeric_attribute(menu, "data-sub-menu-hide-delay"),
        Some("200")
    );
    assert!(!menu.contains("data-sub-menu-width="));
}

#[test]
fn explicit_presentations_width_and_hover_overrides_reach_the_panel() {
    let html = render(|| {
        rsx! {
            DropdownMenu { label: "Actions",
                DropdownMenuSubMenu { label: "Flyout",
                    presentation: DropdownMenuSubMenuPresentation::Flyout,
                    delay: 900, hide_delay: 1200, menu_width: "320px".to_owned(),
                    DropdownMenuItem { label: "Archive" }
                }
                DropdownMenuSubMenu { label: "Drill in",
                    presentation: DropdownMenuSubMenuPresentation::DrillIn,
                    DropdownMenuItem { label: "Archive" }
                }
            }
        }
    });
    let flyout = tag_with(&html, "data-dropdown-sub-menu=\"flyout\"");
    assert_eq!(
        numeric_attribute(flyout, "data-sub-menu-delay"),
        Some("900")
    );
    assert_eq!(
        numeric_attribute(flyout, "data-sub-menu-hide-delay"),
        Some("1200")
    );
    assert!(flyout.contains("data-sub-menu-width=\"320px\""));
    assert!(tag_with(&html, "data-dropdown-sub-menu=\"drill-in\"").contains("role=\"menu\""));
}

#[test]
fn disabled_and_loading_are_independent_and_spinner_replaces_caret() {
    let html = render(|| {
        rsx! {
            DropdownMenu { label: "Actions",
                DropdownMenuSubMenu { id: "disabled", label: "Disabled", is_disabled: true,
                    DropdownMenuItem { label: "Archive" }
                }
                DropdownMenuSubMenu { id: "loading", label: "Loading", has_spinner: true,
                    DropdownMenuItem { label: "Archive" }
                }
                DropdownMenuSubMenu { id: "disabled-loading", label: "Disabled loading",
                    is_disabled: true, has_spinner: true,
                    DropdownMenuItem { label: "Archive" }
                }
            }
        }
    });
    let disabled = tag_with(&html, "id=\"disabled\"");
    assert!(disabled.contains("aria-disabled=\"true\""));
    assert!(!disabled.contains("aria-busy="));
    let loading = tag_with(&html, "id=\"loading\"");
    assert!(loading.contains("aria-busy=\"true\""));
    assert!(!loading.contains("aria-disabled="));
    let both = tag_with(&html, "id=\"disabled-loading\"");
    assert!(both.contains("aria-disabled=\"true\"") && both.contains("aria-busy=\"true\""));
    assert_eq!(html.matches("astryx-dropdown-sub-menu__chevron").count(), 1);
    assert_eq!(html.matches("astryx-spinner__rotor").count(), 2);
}

#[test]
fn slots_and_test_id_target_the_menu_inside_a_dialog_but_not_in_context_menu() {
    fn branch() -> Element {
        rsx! {
            DropdownMenuSubMenu { id: "labels-row", label: "Labels", has_spinner: true,
                menu_data_test_id: "labels-menu".to_owned(),
                header: rsx! { input { "aria-label": "Filter labels" } },
                footer: rsx! { button { "Manage labels" } },
                DropdownMenuItem { label: "Design" }
            }
        }
    }
    let dropdown = render(|| rsx! { DropdownMenu { label: "Actions", {branch()} } });
    let row = tag_with(&dropdown, "id=\"labels-row\"");
    assert!(row.contains("aria-haspopup=\"dialog\"") && row.contains("aria-busy=\"true\""));
    assert!(!dropdown.contains("astryx-dropdown-sub-menu__chevron"));
    let menu = tag_with(&dropdown, "data-testid=\"labels-menu\"");
    assert!(menu.contains("role=\"menu\"") && menu.contains("aria-labelledby=\"labels-row\""));
    assert!(dropdown.contains("data-sub-menu-region=\"header\""));
    assert!(dropdown.contains("data-sub-menu-region=\"footer\""));

    let context =
        render(|| rsx! { ContextMenu { label: "Actions", menu_content: branch(), "Right-click" } });
    let row = tag_with(&context, "id=\"labels-row\"");
    assert!(row.contains("aria-haspopup=\"menu\""));
    assert!(!context.contains("Filter labels") && !context.contains("Manage labels"));
    assert!(tag_with(&context, "data-testid=\"labels-menu\"").contains("role=\"menu\""));
}

#[test]
fn row_host_inputs_preserve_owned_popup_wiring_and_separate_menu_test_id() {
    let html = render(|| {
        rsx! {
            DropdownMenu { label: "Actions",
                DropdownMenuSubMenu {
                    id: "host-row", label: "Resources", class: "caller-row",
                    style: "--caller-marker: preserved", is_disabled: true,
                    menu_data_test_id: "host-menu".to_owned(),
                    attributes: vec![
                        Attribute::new("data-testid", "host-row-test", None, false),
                        Attribute::new("aria-description", "Caller description", None, false),
                        Attribute::new("role", "button", None, false),
                        Attribute::new("tabindex", "42", None, false),
                        Attribute::new("aria-haspopup", "listbox", None, false),
                        Attribute::new("aria-expanded", "true", None, false),
                        Attribute::new("aria-controls", "caller-panel", None, false),
                        Attribute::new("aria-disabled", "false", None, false),
                        Attribute::new("aria-busy", "true", None, false),
                        Attribute::new("data-dropdown-sub-menu-trigger", "false", None, false),
                    ],
                    DropdownMenuItem { label: "Guide" }
                }
            }
        }
    });
    let row = tag_with(&html, "id=\"host-row\"");
    assert!(row.contains("caller-row") && row.contains("--caller-marker: preserved"));
    assert!(row.contains("data-testid=\"host-row-test\""));
    assert!(row.contains("aria-description=\"Caller description\""));
    assert!(row.contains("role=\"menuitem\""));
    assert_eq!(numeric_attribute(row, "tabindex"), Some("-1"));
    assert!(row.contains("aria-haspopup=\"menu\""));
    assert!(row.contains("aria-expanded=\"false\""));
    assert!(row.contains("aria-disabled=\"true\""));
    assert!(!row.contains("aria-busy="));
    assert!(row.contains("data-dropdown-sub-menu-trigger=\"true\""));
    let menu = tag_with(&html, "data-testid=\"host-menu\"");
    assert!(menu.contains("role=\"menu\"") && menu.contains("aria-labelledby=\"host-row\""));
    let panel_id = numeric_attribute(menu, "id").expect("panel id");
    assert_eq!(numeric_attribute(row, "aria-controls"), Some(panel_id));
    assert_ne!(panel_id, "caller-panel");
    assert!(!row.contains("host-menu") && !menu.contains("host-row-test"));
}
