use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;

use astryx_dioxus::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuItem, DropdownMenuSubMenu,
    DropdownMenuSubMenuPresentation, ItemLabel,
};

#[component]
pub(super) fn DropdownSubMenuStates() -> Element {
    let mut visibility = use_signal(String::new);
    let mut clicks = use_signal(|| 0);
    let mut keys = use_signal(|| 0);
    let mut is_pinned = use_signal(|| false);
    let mut drill_visibility = use_signal(String::new);
    rsx! {
        section { id: "dropdown-sub-menu-states",
            h3 { "Submenu states" }
            div { id: "submenu-flyout-example",
                DropdownMenu { label: "Workspace",
                    DropdownMenuItem { label: "Overview" }
                    DropdownMenuSubMenu {
                        id: "submenu-resources", label: "Resources", description: ItemLabel::from("Workspace links"),
                        class: "submenu-host-class", style: "--submenu-host-marker: preserved",
                        presentation: DropdownMenuSubMenuPresentation::Flyout,
                        delay: 80, hide_delay: 500, menu_width: "240px".to_owned(),
                        menu_data_test_id: "resources-menu".to_owned(),
                        on_open_change: move |is_open| visibility.write().push(if is_open { '+' } else { '-' }),
                        onmounted: move |_event: MountedEvent| {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(row) = _event.data().downcast::<WebElement>() {
                                let _ = row.set_attribute("data-mounted", "true");
                            }
                        },
                        attributes: vec![
                            Attribute::new("data-testid", "resources-row", None, false),
                            Attribute::new("aria-description", "Caller row description", None, false),
                            onclick(move |event: MouseEvent| {
                                event.prevent_default();
                                event.stop_propagation();
                                clicks += 1;
                            }),
                            onkeydown(move |event: KeyboardEvent| {
                                event.prevent_default();
                                event.stop_propagation();
                                keys += 1;
                            }),
                        ],
                        DropdownMenuItem { label: "A deliberately long resource label for the workspace" }
                    }
                    DropdownMenuSubMenu {
                        id: "submenu-unavailable", label: "Unavailable", is_disabled: true,
                        attributes: vec![onclick(move |_| clicks += 1), onkeydown(move |_| keys += 1)],
                        DropdownMenuItem { label: "Unavailable shortcut" }
                    }
                }
                output { "data-clicks": "{clicks()}", "data-keys": "{keys()}", "{visibility()}" }
            }
            div { id: "submenu-drill-example",
                DropdownMenu { label: "Preferences",
                    DropdownMenuSubMenu { label: "Projects", presentation: DropdownMenuSubMenuPresentation::DrillIn,
                        on_open_change: move |is_open| drill_visibility.write().push(if is_open { '+' } else { '-' }),
                        DropdownMenuSubMenu { label: "Favorites", presentation: DropdownMenuSubMenuPresentation::DrillIn,
                            DropdownMenuCheckboxItem { label: "Pin project", value: is_pinned(), on_change: move |value| is_pinned.set(value) }
                        }
                    }
                    DropdownMenuSubMenu { label: "Syncing", has_spinner: true,
                        DropdownMenuItem { label: "Status", is_disabled: true }
                    }
                }
            }
            output { id: "submenu-drill-visibility", "{drill_visibility()}" }
            div { id: "submenu-dialog-example",
                DropdownMenu { label: "Labels",
                    DropdownMenuSubMenu { label: "Choose label", menu_data_test_id: "labels-menu".to_owned(),
                        header: rsx! { input { "aria-label": "Filter labels" } },
                        footer: rsx! { button { r#type: "button", "Manage labels" } },
                        DropdownMenuItem { label: "Design" }
                    }
                }
            }
        }
    }
}
