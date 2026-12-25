#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::utils::is_renderable::is_renderable;
use crate::{
    Button, ButtonSize, ButtonVariant, DropdownMenuDivider, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemTarget, DropdownMenuItemVariant, DropdownMenuSubMenu, ItemLabel,
    LayerPlacement,
};

#[cfg(target_arch = "wasm32")]
use super::browser::Controller;
use super::dropdown_menu_context::SubMenuRegions;

/// Requested menu surface. Compound rows always use the anchored surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownMenuPresentation {
    Popover,
    BottomSheet,
    Adaptive,
}

/// Logical alignment along the edge shared with the anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuAlignment {
    #[default]
    Start,
    Center,
    End,
}

impl DropdownMenuAlignment {
    fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// Configuration for the built-in menu button.
#[derive(Clone, PartialEq)]
pub struct DropdownMenuButton {
    pub label: String,
    pub icon: Option<Element>,
    pub end_content: Option<Element>,
    pub is_icon_only: bool,
    pub is_disabled: bool,
    pub variant: ButtonVariant,
    pub size: Option<ButtonSize>,
    pub tooltip: Option<String>,
}

impl Default for DropdownMenuButton {
    fn default() -> Self {
        Self {
            label: "Menu".to_owned(),
            icon: None,
            end_content: None,
            is_icon_only: false,
            is_disabled: false,
            variant: ButtonVariant::default(),
            size: None,
            tooltip: None,
        }
    }
}

/// Spread [`Self::attributes`] onto the interactive root of a custom trigger.
/// The menu controller delegates press, click, and keyboard handling to that
/// element by its ID, so the control may also have its own event callbacks.
#[derive(Clone, PartialEq, Eq)]
pub struct DropdownMenuTriggerProps {
    pub id: String,
    pub aria_haspopup: &'static str,
    pub aria_expanded: bool,
    pub aria_controls: String,
}

impl DropdownMenuTriggerProps {
    /// Native attributes that connect the trigger and the menu controller.
    pub fn attributes(self) -> Vec<Attribute> {
        vec![
            Attribute::new("id", self.id, None, false),
            Attribute::new("aria-haspopup", self.aria_haspopup, None, false),
            Attribute::new("aria-expanded", self.aria_expanded.to_string(), None, false),
            Attribute::new("aria-controls", self.aria_controls, None, false),
        ]
    }
}

/// A menu action or destination. Nonempty `items` make it a submenu instead.
#[derive(Clone, PartialEq)]
pub struct DropdownMenuItemData {
    /// Stable key when data changes order, also exposed as the row's DOM ID.
    pub id: Option<String>,
    pub label: ItemLabel,
    pub description: Option<ItemLabel>,
    pub icon: Option<Element>,
    pub end_content: Option<Element>,
    pub variant: DropdownMenuItemVariant,
    pub is_disabled: bool,
    pub has_close_on_select: bool,
    pub onclick: Option<EventHandler<MouseEvent>>,
    pub href: Option<String>,
    pub target: DropdownMenuItemTarget,
    pub rel: Option<String>,
    pub items: Option<Vec<DropdownMenuOption>>,
}

impl DropdownMenuItemData {
    /// An enabled action that closes the menu when selected.
    pub fn new(label: impl Into<ItemLabel>) -> Self {
        Self {
            id: None,
            label: label.into(),
            description: None,
            icon: None,
            end_content: None,
            variant: DropdownMenuItemVariant::Default,
            is_disabled: false,
            has_close_on_select: true,
            onclick: None,
            href: None,
            target: DropdownMenuItemTarget::SameTab,
            rel: None,
            items: None,
        }
    }
}

/// Data-driven entries; entrances with custom state can instead use compound rows.
#[derive(Clone, PartialEq)]
pub enum DropdownMenuOption {
    Item(DropdownMenuItemData),
    Divider,
    Section {
        id: Option<String>,
        title: Option<String>,
        items: Vec<DropdownMenuOption>,
    },
}

/// A menu with either data-driven items or caller-composed anchored rows.
#[component]
pub fn DropdownMenu(
    #[props(default)] label: String,
    #[props(default = rsx! {})] children: Element,
    #[props(default = LayerPlacement::Below)] placement: LayerPlacement,
    #[props(default)] is_disabled: bool,
    /// Trigger icon, when supplied.
    #[props(default)]
    trigger_icon: Option<Element>,
    /// Hide visible trigger text while retaining its accessible name.
    #[props(default)]
    is_trigger_icon_only: bool,
    #[props(default)] trigger_variant: ButtonVariant,
    #[props(default)] trigger_size: Option<ButtonSize>,
    #[props(default)] trigger_tooltip: Option<String>,
    #[props(default)] button: Option<DropdownMenuButton>,
    #[props(default, into)] render_trigger: Option<Callback<DropdownMenuTriggerProps, Element>>,
    #[props(default = true)] has_chevron: bool,
    #[props(default)] items: Option<Vec<DropdownMenuOption>>,
    #[props(default)] presentation: Option<DropdownMenuPresentation>,
    #[props(default)] alignment: DropdownMenuAlignment,
    #[props(default)] is_menu_open: Option<bool>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    /// Minimum width for lengths; intrinsic and CSS-wide keywords set the width itself.
    #[props(default)]
    menu_width: Option<String>,
    /// Pixel cap for the anchored surface, further bounded by the viewport.
    #[props(default)]
    menu_max_height: Option<u32>,
    #[props(default)] header: Option<Element>,
    #[props(default)] footer: Option<Element>,
) -> Element {
    let id = use_hook(|| format!("astryx-dropdown-menu-{}", current_scope_id().0));
    let trigger_id = format!("{id}-trigger");
    let default_label = use_message("@astryx.dropdownMenu.label", "Menu");
    let issue = if !cfg!(debug_assertions) {
        None
    } else if render_trigger.is_some() && button.is_some() {
        Some("button and render_trigger are mutually exclusive; render_trigger takes precedence")
    } else if items.is_some() && is_renderable(&children) {
        Some("items and children are mutually exclusive; items take precedence")
    } else if items.is_none()
        && matches!(
            presentation,
            Some(DropdownMenuPresentation::BottomSheet | DropdownMenuPresentation::Adaptive)
        )
    {
        Some("compound children only support anchored presentation")
    } else {
        None
    };
    use_context_provider(|| SubMenuRegions::Enabled);
    let header = header.filter(is_renderable);
    let footer = footer.filter(is_renderable);
    let has_regions = header.is_some() || footer.is_some();
    let requested = match (items.is_some(), presentation) {
        (true, Some(DropdownMenuPresentation::BottomSheet)) => "sheet",
        (true, Some(DropdownMenuPresentation::Adaptive)) => "adaptive",
        (_, Some(DropdownMenuPresentation::Popover)) => "popover",
        _ => "default",
    };
    let has_frame = has_regions || matches!(requested, "sheet" | "adaptive");
    let menu_id = if has_frame {
        format!("{id}-rows")
    } else {
        id.clone()
    };
    let compact_sheet = use_signal(|| false);
    let internal_open = use_signal(|| false);
    let is_sheet = requested == "sheet" || (requested == "adaptive" && compact_sheet());
    let has_dialog = is_sheet || has_regions;
    let is_open = is_menu_open.unwrap_or_else(&*internal_open);
    #[cfg(target_arch = "wasm32")]
    let onmounted = {
        let mut internal_open = internal_open;
        let mut compact_sheet = compact_sheet;
        let notify = use_callback(move |next| {
            if is_menu_open.is_none() {
                internal_open.set(next);
            }
            if let Some(handler) = on_open_change {
                handler.call(next);
            }
        });
        let sheet_changed = use_callback(move |value| compact_sheet.set(value));
        let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
        let cleanup = controller.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));
        move |event: MountedEvent| {
            drop(controller.borrow_mut().take());
            let mounted = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .and_then(|surface| Controller::mount(surface, notify, sheet_changed));
            *controller.borrow_mut() = mounted;
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = on_open_change;
    let button = button.unwrap_or(DropdownMenuButton {
        label: if label.is_empty() {
            default_label
        } else {
            label
        },
        icon: trigger_icon,
        is_disabled,
        is_icon_only: is_trigger_icon_only,
        variant: trigger_variant,
        size: trigger_size,
        tooltip: trigger_tooltip,
        end_content: None,
    });
    let row_size = button.size.unwrap_or_default().as_str();
    let trigger_props = DropdownMenuTriggerProps {
        id: trigger_id.clone(),
        aria_haspopup: if has_dialog { "dialog" } else { "menu" },
        aria_expanded: is_open,
        aria_controls: if has_dialog {
            id.clone()
        } else {
            menu_id.clone()
        },
    };
    let trigger = if let Some(render) = render_trigger {
        render.call(trigger_props)
    } else {
        let chevron = has_chevron.then(|| rsx! {
            svg { width: "12", height: "12", view_box: "0 0 12 12", "aria-hidden": "true",
                path { d: "m3 4.5 3 3 3-3", fill: "none", stroke: "currentColor", stroke_linecap: "round", stroke_linejoin: "round" }
            }
        });
        let mut icon = button.icon;
        let end_content = button.end_content.or(chevron);
        if button.is_icon_only && end_content.is_some() {
            icon = Some(
                rsx! { span { class: "astryx-dropdown-menu__trigger-icons", {icon} {end_content.clone()} } },
            );
        }
        let end_content = if button.is_icon_only {
            None
        } else {
            end_content
        };
        let mut attributes = trigger_props.attributes();
        attributes.push(Attribute::new("data-dropdown-menu-button", "", None, false));
        rsx! {
            Button { label: button.label, icon, end_content, variant: button.variant,
                is_icon_only: button.is_icon_only, is_disabled: button.is_disabled,
                size: button.size, tooltip: if is_open { None } else { button.tooltip },
                attributes,
            }
        }
    };
    let rows = match items {
        Some(items) => rsx! { MenuOptions { items } },
        None => children,
    };
    let content = if has_frame {
        rsx! {
            if header.is_some() { div { class: "astryx-dropdown-menu__region", "data-menu-region": "header", {header} } }
            div { id: menu_id.clone(), class: "astryx-dropdown-menu__rows", role: "menu", tabindex: -1,
                "aria-labelledby": trigger_id.clone(), {rows}
            }
            if footer.is_some() { div { class: "astryx-dropdown-menu__region", "data-menu-region": "footer", {footer} } }
        }
    } else {
        rows
    };
    rsx! {
        {trigger}
        div { id: id.clone(), class: "astryx-dropdown-menu", tabindex: -1, popover: "manual",
            style: "position-anchor:--{id}",
            "data-menu-diagnostic": issue,
            role: if has_dialog { "dialog" } else if has_frame { "none" } else { "menu" },
            "aria-modal": has_dialog.then_some("true"),
            "aria-labelledby": trigger_id,
            "data-menu-list": menu_id,
            "data-menu-controlled": is_menu_open.map(|open| open.to_string()),
            "data-menu-presentation": requested,
            "data-menu-row-size": row_size,
            "data-menu-regions": has_regions.to_string(),
            "data-menu-width": menu_width,
            "data-menu-max-height": menu_max_height.map(|height| format!("{height}px")),
            "data-placement": placement.as_str(), "data-alignment": alignment.as_str(),
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                onmounted(event);
                #[cfg(not(target_arch = "wasm32"))]
                let _ = event;
            },
            {content}
        }
    }
}

#[component]
fn MenuOptions(items: Vec<DropdownMenuOption>) -> Element {
    let entries = items.into_iter().enumerate().map(|(index, entry)| match entry {
        DropdownMenuOption::Divider => rsx! { DropdownMenuDivider { key: "divider-{index}" } },
        DropdownMenuOption::Section { id, title, items } => {
            let key = id.map_or_else(|| format!("section-index-{index}"), |id| format!("section-id-{id}"));
            let title = title.map(|title| rsx! { "{title}" });
            rsx! { DropdownMenuGroup { key: "{key}", title, MenuOptions { items } } }
        }
        DropdownMenuOption::Item(item) => {
            let key = item.id.as_ref().map_or_else(|| format!("item-index-{index}"), |id| format!("item-id-{id}"));
            if let Some(items) = item.items.filter(|items| !items.is_empty()) {
                rsx! {
                    DropdownMenuSubMenu { key: "{key}", id: item.id, label: item.label, description: item.description,
                        icon: item.icon, is_disabled: item.is_disabled,
                        MenuOptions { items }
                    }
                }
            } else {
                rsx! {
                    DropdownMenuItem { key: "{key}", id: item.id, label: item.label, description: item.description,
                        icon: item.icon, end_content: item.end_content, variant: item.variant,
                        is_disabled: item.is_disabled, has_close_on_select: item.has_close_on_select,
                        onclick: item.onclick, href: item.href, target: item.target, rel: item.rel,
                    }
                }
            }
        }
    });
    rsx! { {entries} }
}
