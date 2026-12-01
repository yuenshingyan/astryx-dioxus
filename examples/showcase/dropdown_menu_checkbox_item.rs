use dioxus::events::onmounted as mounted_attribute;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;

use astryx_dioxus::{
    Badge, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuGroup, Icon, IconSize,
};

#[component]
pub(super) fn DropdownMenuCheckboxItemExamples() -> Element {
    let mut is_grid_visible = use_signal(|| true);
    let mut are_labels_visible = use_signal(|| false);
    let mut are_guides_visible = use_signal(|| false);
    let mut is_snapping_enabled = use_signal(|| false);
    rsx! {
        section { id: "dropdown-menu-checkbox-item-examples",
            h2 { "DropdownMenuCheckboxItem" }
            p { "Toggle grid and labels without leaving the menu, or toggle snapping to close it." }
            DropdownMenu { label: "Display options",
                DropdownMenuGroup { title: rsx! { "Canvas display" },
                    DropdownMenuCheckboxItem {
                        id: "menu-checkbox-grid", label: "Show grid", value: is_grid_visible(),
                        description: Some("Draw a grid behind the canvas".into()),
                        icon: rsx! { Icon { icon: "viewColumns", size: IconSize::Small, color: "var(--color-icon-secondary)" } },
                        end_content: rsx! { Badge { label: "Canvas" } },
                        on_change: move |checked| is_grid_visible.set(checked),
                        attributes: vec![mounted_attribute(move |_event: MountedEvent| {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(element) = _event.data().downcast::<WebElement>() {
                                let _ = element.set_attribute("data-mounted-root", &element.id());
                            }
                        })],
                    }
                    DropdownMenuCheckboxItem {
                        id: "menu-checkbox-labels", label: "Show labels", value: are_labels_visible(),
                        on_change: move |checked| are_labels_visible.set(checked),
                    }
                    DropdownMenuCheckboxItem {
                        id: "menu-checkbox-guides", label: "Guides unavailable", value: are_guides_visible(),
                        is_disabled: true, has_close_on_select: true,
                        on_change: move |checked| are_guides_visible.set(checked),
                    }
                    DropdownMenuCheckboxItem {
                        id: "menu-checkbox-snapping", label: "Snap to grid", value: is_snapping_enabled(),
                        has_close_on_select: true, on_change: move |checked| is_snapping_enabled.set(checked),
                    }
                }
            }
        }
    }
}
