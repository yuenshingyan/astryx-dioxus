use dioxus::prelude::*;

use crate::{Icon, IconSize, Item, ItemLabel, ItemLayout};

use super::selector_row_layout_context::SelectorRowLayout;

/// Presentational content for a selector option or selected value.
/// Return it from `SelectorWithOptions`'s `render_option` or `render_value`;
/// the selector owns selection, disabled state, and keyboard interaction.
#[component]
pub fn SelectorOption(
    /// Primary option text or rich inline content.
    #[props(into)]
    label: ItemLabel,
    /// Supporting content after or below the label.
    #[props(default)]
    description: Option<ItemLabel>,
    /// Caller-rendered leading artwork.
    #[props(default)]
    icon: Option<Element>,
    /// Semantic Icon name, rendered as a small, secondary decorative icon.
    /// Caller-rendered `icon` takes precedence when both are supplied.
    #[props(default)]
    icon_name: Option<String>,
    /// Arrangement of the label and description. An InputGroup trigger forces inline.
    #[props(default)]
    layout: ItemLayout,
    /// Caller-rendered trailing content.
    #[props(default)]
    end_content: Option<Element>,
    /// Additional classes on the Item root.
    #[props(default)]
    class: String,
    /// Additional inline declarations on the Item root.
    #[props(default)]
    style: String,
) -> Element {
    let layout = if try_consume_context::<SelectorRowLayout>().is_some() {
        ItemLayout::Inline
    } else {
        layout
    };
    let icon = icon.or_else(|| {
        let name = icon_name
            .filter(|name| !name.trim().is_empty() && !name.chars().any(char::is_control))?;
        Some(rsx! { Icon { icon: name, size: IconSize::Small, color: "secondary" } })
    });
    rsx! {
        Item { label, description, start_content: icon, layout, end_content,
            class: format!("astryx-selector-option {class}"), style,
        }
    }
}
