use dioxus::prelude::*;

use astryx_dioxus::{ElementSize, NavHeadingMenu, NavHeadingMenuItem};

#[component]
pub(super) fn NavHeadingMenuItemExamples() -> Element {
    let mut selected = use_signal(|| 0);
    let mut captured = use_signal(|| 0);
    let mut bubbled = use_signal(|| 0);
    let mut mounted_id = use_signal(String::new);
    let mut capture_keys = use_signal(String::new);
    let mut bubble_keys = use_signal(String::new);
    rsx! {
        section { id: "nav-heading-menu-item-examples", "data-astryx-theme": "neutral",
            h2 { "NavHeadingMenuItem" }
            p { "Focus the inline menu to try arrow keys or type a letter. This preview cancels A in capture and D in bubble." }
            NavHeadingMenu { id: "heading-menu-products", tabindex: "0", "aria-label": "Products", size: ElementSize::Small, style: "max-width:240px",
                onmounted: move |event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(root) = event.data().downcast::<web_sys::Element>() {
                        mounted_id.set(root.id());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = event;
                        mounted_id.set(String::new());
                    }
                },
                onkeydown_capture: move |event: KeyboardEvent| {
                    capture_keys.set(event.key().to_string());
                    if event.key() == Key::Character("a".into()) {
                        captured += 1;
                        event.prevent_default();
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    bubble_keys.set(event.key().to_string());
                    if event.key() == Key::Character("d".into()) {
                        bubbled += 1;
                        event.prevent_default();
                    }
                },
                NavHeadingMenuItem { id: "heading-menu-dashboard", label: rsx! { "Dashboard" }, href: "#nav-heading-menu-item-examples" }
                NavHeadingMenuItem { label: rsx! { "Analytics" }, href: "#nav-heading-menu-item-examples" }
                div { id: "heading-menu-divider", role: "separator", style: "height: 1px" }
                NavHeadingMenuItem { id: "heading-menu-settings", label: rsx! { "Settings" }, description: rsx! { "Manage this workspace" }, on_select: move |_| selected += 1 }
                NavHeadingMenuItem { id: "heading-menu-disabled", label: rsx! { "Unavailable" }, href: "#unavailable", is_disabled: true }
            }
            output { id: "heading-menu-host-events", hidden: true,
                "data-captured": "{captured}", "data-bubbled": "{bubbled}", "data-mounted-id": "{mounted_id}",
                "data-capture-key": "{capture_keys}", "data-bubble-key": "{bubble_keys}"
            }
            if selected() > 0 { p { id: "heading-menu-selection", "data-selection-count": "{selected}", "Settings selected" } }
        }
    }
}
