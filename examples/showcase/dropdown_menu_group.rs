use dioxus::prelude::*;

use astryx_dioxus::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuDivider, DropdownMenuGroup,
    DropdownMenuRadioGroup, DropdownMenuRadioItem,
};

#[component]
pub(super) fn DropdownMenuGroupExamples() -> Element {
    rsx! {
        section { id: "dropdown-menu-group-examples", "data-astryx-theme": "neutral",
            h2 { "DropdownMenuGroup" }
            p { "The inline action preview uses native buttons." }
            h3 { "Actions" }
            DropdownMenuGroup { id: "menu-group-history", title: rsx! { "Version history" },
                button { r#type: "button", "Restore this version" }
                button { r#type: "button", "Compare with current" }
            }
            DropdownMenuDivider {}
            DropdownMenuGroup { title: rsx! { "Add to message" },
                button { r#type: "button", "As a link" }
                button { r#type: "button", "As a snippet" }
            }
            DropdownMenuGroupWithSelectable {}
        }
    }
}

#[component]
fn DropdownMenuGroupWithSelectable() -> Element {
    let mut model = use_signal(|| "balanced".to_owned());
    let mut is_notify_enabled = use_signal(|| true);
    let mut is_retry_enabled = use_signal(|| false);
    rsx! {
        section { id: "dropdown-menu-group-with-selectable",
            h3 { "DropdownMenuGroup — Selectable rows" }
            DropdownMenu { label: "Run settings",
                DropdownMenuGroup { title: rsx! { "Model" },
                    DropdownMenuRadioGroup {
                        id: "run-settings-model", label: "Model", value: model(),
                        on_change: move |value| model.set(value), has_close_on_select: false,
                        DropdownMenuRadioItem { value: "fast", label: "Fast" }
                        DropdownMenuRadioItem { value: "balanced", label: "Balanced" }
                        DropdownMenuRadioItem { value: "thorough", label: "Thorough" }
                    }
                }
                DropdownMenuDivider {}
                DropdownMenuGroup { title: rsx! { "On completion" },
                    DropdownMenuCheckboxItem { label: "Notify me", value: is_notify_enabled(), on_change: move |value| is_notify_enabled.set(value) }
                    DropdownMenuCheckboxItem { label: "Retry on failure", value: is_retry_enabled(), on_change: move |value| is_retry_enabled.set(value) }
                }
            }
        }
    }
}
