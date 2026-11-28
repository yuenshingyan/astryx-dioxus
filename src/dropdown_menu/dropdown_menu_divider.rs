//! Menu separator adapted from Astryx DropdownMenuDivider.tsx.

use dioxus::prelude::*;

use crate::divider::Divider;

/// A nonfocusable horizontal separator between groups of menu items.
#[component]
pub fn DropdownMenuDivider(
    /// Caller classes appended to the separator's theme targets.
    #[props(default)]
    class: String,
    /// Caller inline declarations, including overrides for the default menu spacing.
    #[props(default)]
    style: String,
    /// Mounted callback on the separator element.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Native root attributes, except owned semantics, focusability and rule metadata.
    /// Use the dedicated `class` and `style` props for styling.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let class = if class.is_empty() {
        "astryx-dropdown-menu-divider".into()
    } else {
        format!("astryx-dropdown-menu-divider {class}")
    };
    let attributes = attributes
        .into_iter()
        .filter(|attribute| {
            // HTML folds case; a spread must not shadow the dedicated styling
            // props or the metadata that selects Divider's geometry and paint.
            ![
                "role",
                "aria-orientation",
                "tabindex",
                "contenteditable",
                "autofocus",
                "class",
                "style",
                "data-orientation",
                "data-variant",
            ]
            .iter()
            .any(|name| attribute.name.eq_ignore_ascii_case(name))
        })
        .collect();
    rsx! { Divider { class, style, onmounted, attributes } }
}
