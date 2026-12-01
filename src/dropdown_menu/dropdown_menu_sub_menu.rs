use dioxus::core::current_scope_id;
use dioxus::events::onmounted as mounted_attribute;
use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::utils::is_renderable::is_renderable;
use crate::{Item, ItemLabel, Spinner, SpinnerSize};

use super::dropdown_menu_context::SubMenuRegions;

/// How a submenu presents its children.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuSubMenuPresentation {
    /// Open an anchored surface beside the row.
    Flyout,
    /// Replace the current rows in the same surface.
    DrillIn,
    /// Choose drill-in on coarse pointers when the containing menu opens.
    #[default]
    Adaptive,
}

impl DropdownMenuSubMenuPresentation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Flyout => "flyout",
            Self::DrillIn => "drill-in",
            Self::Adaptive => "adaptive",
        }
    }
}

/// A row that opens a nested flyout or drills into the current menu surface.
#[component]
pub fn DropdownMenuSubMenu(
    #[props(into)] label: ItemLabel,
    children: Element,
    #[props(default)] description: Option<ItemLabel>,
    #[props(default)] icon: Option<Element>,
    #[props(default)] is_disabled: bool,
    #[props(default)] has_spinner: bool,
    #[props(default)] presentation: DropdownMenuSubMenuPresentation,
    /// Hover open delay in milliseconds.
    #[props(default = 150)]
    delay: u32,
    /// Hover close delay in milliseconds.
    #[props(default = 200)]
    hide_delay: u32,
    /// CSS minimum inline size for a flyout (e.g. `"240px"`).
    #[props(default)]
    menu_width: Option<String>,
    #[props(default)] header: Option<Element>,
    #[props(default)] footer: Option<Element>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    /// Receives the trigger row's mounted element.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)] menu_data_test_id: Option<String>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let panel_id = use_hook(|| format!("astryx-dropdown-sub-menu-{}", current_scope_id().0));
    let trigger = id.unwrap_or_else(|| format!("{panel_id}-trigger"));
    let list_id = if matches!(
        try_consume_context::<SubMenuRegions>(),
        Some(SubMenuRegions::Enabled)
    ) && (header.as_ref().is_some_and(is_renderable)
        || footer.as_ref().is_some_and(is_renderable))
    {
        Some(format!("{panel_id}-rows"))
    } else {
        None
    };
    let has_regions = list_id.is_some();
    let back = use_message("@astryx.dropdownMenu.back", "Back");
    let back_to = use_message("@astryx.dropdownMenu.backTo", "Back to {parent}");
    let mut attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "role"
                    | "tabindex"
                    | "aria-haspopup"
                    | "aria-expanded"
                    | "aria-controls"
                    | "aria-disabled"
                    | "aria-busy"
                    | "data-dropdown-sub-menu-trigger"
                    | "onmounted"
            )
        })
        .collect::<Vec<_>>();
    if let Some(onmounted) = onmounted {
        attributes.push(mounted_attribute(onmounted));
    }
    let mut controller = use_signal(|| None::<document::Eval>);
    let notify = use_callback(move |open| {
        if let Some(handler) = on_open_change {
            handler.call(open);
        }
    });
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let mount_id = panel_id.clone();
    let back_label = back.clone();
    let content = rsx! {
        button { class: "astryx-dropdown-menu-item", r#type: "button", role: "menuitem", tabindex: -1,
            "data-dropdown-back": "", "data-back-label": back_label, "data-back-to": back_to, {back}
        }
        {children}
    };
    let rows = if let Some(list_id) = list_id {
        rsx! {
            if let Some(header) = header.filter(is_renderable) {
                div { class: "astryx-dropdown-menu__region", "data-sub-menu-region": "header", {header} }
            }
            div { id: list_id, class: "astryx-dropdown-menu__rows", role: "menu", tabindex: -1,
                "aria-labelledby": trigger.clone(), "data-testid": menu_data_test_id.clone(), {content} }
            if let Some(footer) = footer.filter(is_renderable) {
                div { class: "astryx-dropdown-menu__region", "data-sub-menu-region": "footer", {footer} }
            }
        }
    } else {
        content
    };
    rsx! {
        Item { attributes, id: trigger.clone(), label, description, start_content: icon,
            class: "astryx-dropdown-menu-item astryx-dropdown-sub-menu__trigger {class}",
            style: "{style};anchor-name:--{panel_id}", role: "menuitem", tabindex: -1,
            "aria-haspopup": if has_regions { "dialog" } else { "menu" },
            "aria-expanded": "false", "aria-controls": panel_id.clone(),
            "aria-disabled": is_disabled.then_some("true"), "aria-busy": has_spinner.then_some("true"),
            "data-dropdown-sub-menu-trigger": "true",
            end_content: rsx! {
                if has_spinner {
                    Spinner { size: SpinnerSize::Small, is_decorative: true }
                } else {
                    span { class: "astryx-dropdown-sub-menu__chevron", "aria-hidden": "true", "›" }
                }
            },
        }
        div { id: panel_id.clone(), class: "astryx-dropdown-menu astryx-dropdown-sub-menu",
            role: if has_regions { "dialog" } else { "menu" }, tabindex: -1,
            popover: "manual", "aria-labelledby": trigger, "aria-modal": has_regions.then_some("true"),
            "data-dropdown-sub-menu": presentation.as_str(), "data-sub-menu-width": menu_width,
            "data-sub-menu-delay": delay, "data-sub-menu-hide-delay": hide_delay,
            "data-testid": if has_regions { None } else { menu_data_test_id },
            style: "position-anchor:--{panel_id}",
            onmounted: move |_| {
                if let Some(previous) = *controller.peek() { let _ = previous.send(()); }
                let mut eval = document::eval(include_str!("submenu_visibility.js"));
                let _ = eval.send(mount_id.clone());
                controller.set(Some(eval));
                spawn(async move {
                    while let Ok(open) = eval.recv::<bool>().await { notify.call(open); }
                });
            },
            div { class: "astryx-dropdown-sub-menu__body", {rows} }
        }
    }
}
