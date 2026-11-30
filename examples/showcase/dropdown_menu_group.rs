use dioxus::events::onmounted as mounted_attribute;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;

use astryx_dioxus::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuDivider, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuRadioGroup, DropdownMenuRadioItem, Icon, IconSize, ToastOptions,
    ToastViewport, use_toast,
};

#[component]
pub(super) fn DropdownMenuGroupExamples() -> Element {
    rsx! {
        section { id: "dropdown-menu-group-examples", "data-astryx-theme": "neutral",
            h2 { "DropdownMenuGroup" }
            ToastViewport { DropdownMenuGroupShowcase {} }
            DropdownMenuGroupWithSelectable {}
        }
    }
}

#[component]
fn DropdownMenuGroupShowcase() -> Element {
    let show_toast = use_toast();
    let notify = move |message: &'static str| {
        let show_toast = show_toast.clone();
        EventHandler::new(move |_: MouseEvent| {
            if let Some(show) = &show_toast {
                show(ToastOptions::new(rsx! { "{message}" }));
            }
        })
    };
    rsx! {
        div { id: "dropdown-menu-group-showcase",
            p { "Use arrow keys or type a row's first letter. The group headings are not focus stops." }
            DropdownMenu { label: "Version",
                DropdownMenuGroup {
                    id: "menu-group-history", "data-menu-group": "history",
                    title: rsx! { "Version history" },
                    attributes: vec![mounted_attribute(move |_event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(element) = _event.data().downcast::<WebElement>() {
                            let _ = element.set_attribute("data-mounted-root", &element.id());
                        }
                    })],
                    DropdownMenuItem { label: "Restore this version", icon: rsx! { Icon { icon: "arrowDown", size: IconSize::Small } },
                        onclick: notify("Demo: this version would be restored here"),
                    }
                    DropdownMenuItem { label: "Compare with current", icon: rsx! { Icon { icon: "copy", size: IconSize::Small } },
                        onclick: notify("Demo: a comparison with the current version would open here"),
                    }
                }
                DropdownMenuDivider {}
                DropdownMenuGroup { title: rsx! { "Add to message" },
                    DropdownMenuItem { label: "As a link", icon: rsx! { Icon { icon: "externalLink", size: IconSize::Small } },
                        onclick: notify("Demo: a link would be added to your message here"),
                    }
                    DropdownMenuItem { label: "As a snippet", onclick: notify("Demo: a snippet would be added to your message here") }
                }
            }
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
            p { "Radio and checkbox rows use the compound menu API." }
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
