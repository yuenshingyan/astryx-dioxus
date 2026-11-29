use dioxus::prelude::*;

use astryx_dioxus::{
    ButtonVariant, DropdownMenuItemData, DropdownMenuItemVariant, DropdownMenuOption,
    DropdownMenuPresentation, MoreMenu,
};

const ACTIONS: [&str; 3] = ["Edit", "Duplicate", "Delete"];
const EDIT: &str = "M4 16l-1 5 5-1L21 7l-4-4L4 16Zm10-10 4 4";
const COPY: &str = "M8 8V3h13v13h-5M3 8h13v13H3z";
const SHARE: &str = "M12 15V3m-4 4 4-4 4 4M6 10H4v11h16V10h-2";
const DELETE: &str = "M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15m-8 4v7m4-7v7";

fn action_icon(path: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
            stroke_linecap: "round", stroke_linejoin: "round", path { d: path }
        }
    }
}

fn icon_action(label: &'static str, path: &'static str) -> DropdownMenuItemData {
    DropdownMenuItemData {
        icon: Some(action_icon(path)),
        ..DropdownMenuItemData::new(label)
    }
}

#[component]
fn MoreMenuShowcase() -> Element {
    let mut action = use_signal(|| "No action selected");
    let items = ACTIONS
        .map(|label| {
            DropdownMenuOption::Item(DropdownMenuItemData {
                onclick: Some(EventHandler::new(move |_| action.set(label))),
                ..DropdownMenuItemData::new(label)
            })
        })
        .to_vec();
    rsx! {
        section { id: "more-menu-showcase",
            h2 { "MoreMenu" }
            MoreMenu { items }
            MoreMenu { label: "Unavailable options", is_disabled: true,
                items: vec![DropdownMenuOption::Item(DropdownMenuItemData::new("Edit"))],
            }
            output { "{action()}" }
        }
    }
}

#[component]
fn MoreMenuDefaultMoreMenu() -> Element {
    rsx! {
        section { id: "more-menu-default",
            h3 { "MoreMenu — Default" }
            MoreMenu { items: ACTIONS.map(|label| DropdownMenuOption::Item(DropdownMenuItemData::new(label))).to_vec() }
        }
    }
}

#[component]
fn MoreMenuWithDividers() -> Element {
    rsx! {
        section { id: "more-menu-with-dividers",
            h3 { "MoreMenu — With Dividers" }
            MoreMenu { variant: ButtonVariant::Secondary,
                items: vec![
                    DropdownMenuOption::Item(icon_action("Edit", EDIT)),
                    DropdownMenuOption::Item(icon_action("Duplicate", COPY)),
                    DropdownMenuOption::Divider,
                    DropdownMenuOption::Item(DropdownMenuItemData {
                        variant: DropdownMenuItemVariant::Destructive,
                        ..icon_action("Delete", DELETE)
                    }),
                ],
            }
        }
    }
}

#[component]
fn MoreMenuWithSections() -> Element {
    rsx! {
        section { id: "more-menu-with-sections",
            h3 { "MoreMenu — With Sections" }
            MoreMenu { variant: ButtonVariant::Secondary, label: "Document actions",
                items: vec![
                    DropdownMenuOption::Section {
                        id: None, title: Some("Actions".to_owned()), items: vec![
                            DropdownMenuOption::Item(icon_action("Edit", EDIT)),
                            DropdownMenuOption::Item(icon_action("Duplicate", COPY)),
                        ],
                    },
                    DropdownMenuOption::Section {
                        id: None, title: Some("Danger zone".to_owned()), items: vec![
                            DropdownMenuOption::Item(icon_action("Delete", DELETE)),
                        ],
                    },
                ],
            }
        }
    }
}

#[component]
fn MoreMenuBottomSheet() -> Element {
    let mut is_menu_open = use_signal(|| false);
    let mut action = use_signal(|| "No project action selected");
    let items = [
        (
            "Rename project",
            "Update the project title.",
            EDIT,
            DropdownMenuItemVariant::Default,
        ),
        (
            "Duplicate project",
            "Create a copy in this workspace.",
            COPY,
            DropdownMenuItemVariant::Default,
        ),
        (
            "Share project",
            "Invite people to collaborate.",
            SHARE,
            DropdownMenuItemVariant::Default,
        ),
        (
            "Delete project",
            "Move this project to the trash.",
            DELETE,
            DropdownMenuItemVariant::Destructive,
        ),
    ]
    .into_iter()
    .map(|(label, description, path, variant)| {
        DropdownMenuOption::Item(DropdownMenuItemData {
            description: Some(description.into()),
            onclick: Some(EventHandler::new(move |_| action.set(label))),
            variant,
            ..icon_action(label, path)
        })
    })
    .collect::<Vec<_>>();
    rsx! {
        section { id: "more-menu-bottom-sheet",
            h3 { "MoreMenu — Bottom Sheet" }
            div { style: "display:flex;align-items:center;justify-content:space-between;gap:var(--spacing-4);width:min(100%,360px);padding:var(--spacing-4);border:1px solid var(--color-border-emphasized);border-radius:var(--radius-container)",
                div { style: "display:flex;flex-direction:column;gap:var(--spacing-1)",
                    strong { "Quarterly plan" }
                    span { "Updated a few minutes ago" }
                }
                MoreMenu { label: "Project actions", items, presentation: DropdownMenuPresentation::BottomSheet,
                    is_menu_open: is_menu_open(), on_open_change: move |open| is_menu_open.set(open),
                    "data-testid": "project-actions-trigger",
                }
            }
            output { "{action()}" }
        }
    }
}

#[component]
pub(super) fn MoreMenuExamples() -> Element {
    rsx! {
        section { id: "more-menu-examples",
            MoreMenuShowcase {}
            MoreMenuDefaultMoreMenu {}
            MoreMenuWithDividers {}
            MoreMenuWithSections {}
            MoreMenuBottomSheet {}
        }
    }
}
