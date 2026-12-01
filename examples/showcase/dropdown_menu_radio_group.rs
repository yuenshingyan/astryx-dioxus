use dioxus::events::onmounted;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;

use astryx_dioxus::{
    Badge, DropdownMenu, DropdownMenuRadioGroup, DropdownMenuRadioItem, Icon, IconSize,
};

#[component]
pub(super) fn DropdownMenuRadioGroupExamples() -> Element {
    let mut sort = use_signal(|| None::<String>);
    rsx! {
        section { id: "dropdown-menu-radio-group-examples",
            h2 { "DropdownMenuRadioGroup" }
            h3 { id: "sort-options-heading", "Sort options" }
            DropdownMenu { label: "Sort reports",
                DropdownMenuRadioGroup {
                    id: "sort-options", label: "Sort by", "aria-labelledby": "sort-options-heading",
                    value: sort(), on_change: move |value| sort.set(Some(value)),
                    attributes: vec![onmounted(move |_event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(element) = _event.data().downcast::<WebElement>() {
                            element.set_attribute("data-mounted-root", &element.id()).expect("valid mount marker");
                        }
                    })],
                    DropdownMenuRadioItem { id: "sort-newest", value: "newest", label: "Newest first" }
                    DropdownMenuRadioItem {
                        id: "sort-oldest", value: "oldest", label: "Oldest first",
                        description: Some("Earlier reports first".into()),
                        icon: rsx! { Icon { icon: "clock", size: IconSize::Small, color: "var(--color-icon-secondary)" } },
                        end_content: rsx! { Badge { label: "History" } },
                        attributes: vec![onmounted(move |_event: MountedEvent| {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(element) = _event.data().downcast::<WebElement>() {
                                let _ = element.set_attribute("data-mounted-root", &element.id());
                            }
                        })],
                    }
                    DropdownMenuRadioItem { id: "sort-name", value: "name", label: "Name", is_disabled: true }
                }
            }
        }
    }
}
