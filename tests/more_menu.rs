use dioxus::prelude::*;

use astryx_dioxus::{
    ButtonGroup, ButtonSize, ButtonVariant, DropdownMenuAlignment, DropdownMenuItem,
    DropdownMenuItemData, DropdownMenuOption, DropdownMenuPresentation, LayerPlacement, MoreMenu,
    SizeProvider, Toolbar,
};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn trigger<'a>(html: &'a str, label: &str) -> &'a str {
    let name = format!(" aria-label=\"{label}\"");
    html.match_indices("<button ")
        .filter_map(|(index, _)| html[index..].split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(&name))
        .expect("named trigger")
}

fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
    tag.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("rendered attribute")
        .0
}

#[test]
fn default_trigger_names_its_anchored_menu_and_keeps_compound_children() {
    let html = render(|| rsx! { MoreMenu { DropdownMenuItem { label: "Edit" } } });
    let button = trigger(&html, "More options");
    let id = attr(button, "id");
    let controls = attr(button, "aria-controls");
    assert_eq!(attr(button, "data-size"), "md");
    assert_eq!(attr(button, "data-variant"), "ghost");
    assert_eq!(attr(button, "data-icon-only"), "true");
    assert!(!button.contains("aria-disabled"), "{button}");
    assert!(!button.contains("aria-describedby"), "{button}");
    assert_eq!(attr(button, "aria-haspopup"), "menu");
    assert_eq!(attr(button, "aria-expanded"), "false");
    assert_eq!(html.matches("<circle ").count(), 3, "{html}");
    assert!(html.contains("role=\"tooltip\""), "{html}");
    assert!(html.contains(">More options</div>"), "{html}");
    let panel_id = format!(" id=\"{controls}\"");
    let panel = html
        .split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(&panel_id))
        .expect("controlled panel");
    assert_eq!(attr(panel, "role"), "menu");
    assert_eq!(attr(panel, "aria-labelledby"), id);
    assert_eq!(attr(panel, "data-menu-presentation"), "default");
    assert_eq!(attr(panel, "data-placement"), "below");
    assert_eq!(attr(panel, "data-alignment"), "start");
    assert!(html.contains("role=\"menuitem\""), "{html}");
    assert!(html.contains(">Edit<"), "{html}");
}

#[test]
fn variants_and_explicit_or_surrounding_sizes_reach_the_icon_button() {
    let html = render(|| {
        rsx! {
            SizeProvider { size: ButtonSize::Small,
                MoreMenu { label: "Provider", variant: ButtonVariant::Primary,
                    DropdownMenuItem { label: "Edit" }
                }
                MoreMenu { label: "Explicit", size: ButtonSize::Large, variant: ButtonVariant::Destructive,
                    DropdownMenuItem { label: "Edit" }
                }
                ButtonGroup { label: "Group", size: ButtonSize::Medium,
                    MoreMenu { label: "Group action", variant: ButtonVariant::Secondary,
                        DropdownMenuItem { label: "Edit" }
                    }
                }
            }
            Toolbar { label: "Toolbar", size: ButtonSize::Large,
                end_content: rsx! { MoreMenu { label: "Toolbar action", DropdownMenuItem { label: "Edit" } } },
            }
        }
    });
    for (label, size, variant) in [
        ("Provider", "sm", "primary"),
        ("Explicit", "lg", "destructive"),
        ("Group action", "md", "secondary"),
        ("Toolbar action", "lg", "ghost"),
    ] {
        let button = trigger(&html, label);
        assert_eq!(attr(button, "data-size"), size);
        assert_eq!(attr(button, "data-variant"), variant);
    }
}

#[test]
fn custom_icon_disabled_state_and_host_data_preserve_owned_disclosure() {
    let html = render(|| {
        rsx! {
            MoreMenu {
                label: "Row actions", icon: rsx! { span { "Custom icon" } }, is_disabled: true,
                id: "caller-id", "aria-label": "Caller label", "aria-labelledby": "caller-name",
                "aria-haspopup": "listbox", "aria-expanded": "true", "aria-controls": "caller-panel",
                "data-testid": "row-action-trigger", "data-row": "quarterly-plan",
                DropdownMenuItem { label: "Edit" }
            }
        }
    });
    let button = trigger(&html, "Row actions");
    assert_eq!(attr(button, "aria-disabled"), "true");
    assert_eq!(attr(button, "aria-haspopup"), "menu");
    assert_eq!(attr(button, "aria-expanded"), "false");
    assert_eq!(attr(button, "data-testid"), "row-action-trigger");
    assert_eq!(attr(button, "data-row"), "quarterly-plan");
    assert_eq!(html.matches("data-testid=").count(), 1, "{html}");
    assert!(!html.contains("caller-"), "{html}");
    assert!(!html.contains("Caller label"), "{html}");
    assert!(!html.contains("<circle "), "{html}");
    assert!(html.contains(">Custom icon<"), "{html}");
}

#[test]
fn sheet_uses_shared_data_rows_and_controlled_open_state() {
    let html = render(|| {
        let submenu = DropdownMenuItemData {
            items: Some(vec![DropdownMenuOption::Item(DropdownMenuItemData::new(
                "Archive",
            ))]),
            ..DropdownMenuItemData::new("Manage")
        };
        rsx! {
            MoreMenu { label: "Project actions", is_menu_open: true,
                presentation: DropdownMenuPresentation::BottomSheet,
                "data-testid": "project-trigger",
                items: vec![
                    DropdownMenuOption::Item(DropdownMenuItemData::new("Edit")),
                    DropdownMenuOption::Divider,
                    DropdownMenuOption::Section { id: None, title: Some("Project".to_owned()),
                        items: vec![DropdownMenuOption::Item(submenu)],
                    },
                ],
            }
        }
    });
    let button = trigger(&html, "Project actions");
    assert_eq!(attr(button, "aria-haspopup"), "dialog");
    assert_eq!(attr(button, "aria-expanded"), "true");
    assert_eq!(attr(button, "data-testid"), "project-trigger");
    assert_eq!(html.matches("data-testid=").count(), 1, "{html}");
    for value in [
        "role=\"dialog\"",
        "aria-modal=\"true\"",
        "data-menu-controlled=\"true\"",
        "role=\"menu\"",
        "role=\"menuitem\"",
        "role=\"separator\"",
        "role=\"group\"",
        ">Edit<",
        ">Project<",
        ">Manage<",
        ">Archive<",
    ] {
        assert!(html.contains(value), "Missing {value} in {html}");
    }
}

#[test]
fn forwards_logical_placement_alignment_and_presentation_policy() {
    let html = render(|| {
        rsx! {
            div { dir: "rtl",
                MoreMenu { placement: LayerPlacement::Above, alignment: DropdownMenuAlignment::Center,
                    presentation: DropdownMenuPresentation::Popover,
                    DropdownMenuItem { label: "Edit" }
                }
                MoreMenu { placement: LayerPlacement::Start, alignment: DropdownMenuAlignment::End,
                    presentation: DropdownMenuPresentation::Adaptive,
                    items: vec![DropdownMenuOption::Item(DropdownMenuItemData::new("Edit"))],
                }
                MoreMenu { placement: LayerPlacement::End,
                    DropdownMenuItem { label: "Edit" }
                }
            }
        }
    });
    let panels = html
        .split('<')
        .filter(|tag| tag.contains(" data-menu-presentation=\""));
    let options = panels
        .map(|tag| {
            (
                attr(tag, "data-placement"),
                attr(tag, "data-alignment"),
                attr(tag, "data-menu-presentation"),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        options,
        [
            ("above", "center", "popover"),
            ("start", "end", "adaptive"),
            ("end", "start", "default")
        ]
    );
}
