use dioxus::prelude::*;

use crate::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlignment, DropdownMenuOption,
    DropdownMenuPresentation, DropdownMenuTriggerProps, LayerPlacement,
};

/// An icon-only menu trigger for secondary actions. Keep primary actions visible.
///
/// Supply `items` for data-driven rows, including sections and nested actions,
/// or `children` for a compound, anchored menu. DropdownMenu handles focus,
/// presentation, and press behavior for both forms.
#[component]
pub fn MoreMenu(
    #[props(default = rsx! {})] children: Element,
    /// Menu entries shared with DropdownMenu. Use instead of compound children.
    #[props(default)]
    items: Option<Vec<DropdownMenuOption>>,
    #[props(default = "More options".to_owned())] label: String,
    #[props(default = ButtonVariant::Ghost)] variant: ButtonVariant,
    #[props(default)] size: Option<ButtonSize>,
    #[props(default)] icon: Option<Element>,
    #[props(default)] is_disabled: bool,
    #[props(default = LayerPlacement::Below)] placement: LayerPlacement,
    #[props(default)] alignment: DropdownMenuAlignment,
    /// Omit for anchored presentation with touch/pen press behavior.
    #[props(default)]
    presentation: Option<DropdownMenuPresentation>,
    /// Controlled visibility. Omit to let the menu manage its own state.
    #[props(default)]
    is_menu_open: Option<bool>,
    /// Reports requested visibility changes.
    #[props(default)]
    on_open_change: Option<EventHandler<bool>>,
    /// Host data attributes go on the trigger. Non-data attributes are ignored.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let label = if label.trim().is_empty() {
        "More options".to_owned()
    } else {
        label
    };
    // Use DropdownMenu's custom trigger API to attach host metadata without
    // letting it replace the disclosure attributes supplied by the controller.
    let data_attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            attr.name.strip_prefix("data-").is_some_and(|suffix| {
                !suffix.is_empty() && !suffix.bytes().any(|byte| byte.is_ascii_uppercase())
            })
        })
        .collect();
    let icon = icon.unwrap_or_else(|| rsx! {
        svg { view_box: "0 0 24 24", width: "1em", height: "1em", fill: "currentColor", "aria-hidden": "true",
            for x in [5, 12, 19] {
                circle { cx: "{x}", cy: "12", r: "2" }
            }
        }
    });
    rsx! {
        DropdownMenu {
            items, placement, alignment, presentation, is_menu_open, on_open_change,
            trigger_size: size, has_chevron: false,
            render_trigger: move |trigger: DropdownMenuTriggerProps| {
                let tooltip = (!trigger.aria_expanded).then(|| label.clone());
                let mut attributes = trigger.attributes();
                attributes.extend(data_attributes.iter().cloned());
                rsx! {
                    Button { label: label.clone(), tooltip, icon: icon.clone(), variant, size,
                        is_icon_only: true, is_disabled, attributes,
                    }
                }
            },
            {children}
        }
    }
}
