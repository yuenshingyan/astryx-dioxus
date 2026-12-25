#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::dropdown_menu::SubMenuRegions;
use crate::i18n::use_message;
use crate::{DropdownMenuPresentation, ElementSize, NavHeadingMenu, SizeValue, use_size};

#[cfg(target_arch = "wasm32")]
use super::browser::Controller;

/// Native element used for the context region.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextMenuTriggerAs {
    /// Block region.
    #[default]
    Div,
    /// Inline region for prose.
    Span,
}

/// A context menu for a caller-composed region and menu rows.
/// Provide visible alternate controls for important actions as well.
#[component]
pub fn ContextMenu(
    children: Element,
    menu_content: Element,
    #[props(default)] label: String,
    #[props(default)] size: Option<ElementSize>,
    #[props(default, into)] menu_width: Option<SizeValue>,
    #[props(default)] trigger_as: ContextMenuTriggerAs,
    /// Inline CSS for the trigger wrapper, the Rust equivalent of `triggerXstyle`.
    #[props(default)]
    trigger_xstyle: String,
    #[props(default = DropdownMenuPresentation::Popover)] presentation: DropdownMenuPresentation,
    #[props(default)] is_disabled: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
) -> Element {
    let id = use_hook(|| format!("astryx-context-menu-{}", current_scope_id().0));
    let size = use_size(size);
    let default_label = use_message("@astryx.contextMenu.label", "Context menu");
    let label = if label.is_empty() {
        default_label
    } else {
        label
    };
    let menu_width = menu_width.map(|width| width.as_css()).transpose()?;
    let presentation = match presentation {
        DropdownMenuPresentation::Popover => "popover",
        DropdownMenuPresentation::BottomSheet => "sheet",
        DropdownMenuPresentation::Adaptive => "adaptive",
    };
    let trigger_id = format!("{id}-trigger");
    let trigger_disabled = is_disabled.to_string();
    let trigger = match trigger_as {
        ContextMenuTriggerAs::Div => rsx! {
            div { id: trigger_id, class: "astryx-context-menu__trigger", tabindex: 0,
                style: trigger_xstyle, "data-context-menu-disabled": trigger_disabled, {children}
            }
        },
        ContextMenuTriggerAs::Span => rsx! {
            span { id: trigger_id, class: "astryx-context-menu__trigger", tabindex: 0,
                style: trigger_xstyle, "data-context-menu-disabled": trigger_disabled, {children}
            }
        },
    };
    #[cfg(target_arch = "wasm32")]
    let onmounted = {
        let notify = use_callback(move |open| {
            if let Some(handler) = on_open_change {
                handler.call(open);
            }
        });
        let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
        let cleanup = controller.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));
        move |event: MountedEvent| {
            drop(controller.borrow_mut().take());
            let mounted = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .and_then(|menu| Controller::mount(menu, notify));
            *controller.borrow_mut() = mounted;
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = on_open_change;
    let rows = rsx! {
        NavHeadingMenu { id: "{id}-rows", class: "astryx-context-menu__rows", size, tabindex: -1,
            "aria-label": label,
            {menu_content}
        }
    };
    rsx! {
        {trigger}
        div { id: id.clone(), class: "astryx-context-menu", popover: "manual", tabindex: -1,
            "data-menu-row-size": size.as_str(), "data-menu-presentation": presentation,
            "data-menu-width": menu_width, "data-menu-disabled": is_disabled.to_string(),
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                onmounted(event);
                #[cfg(not(target_arch = "wasm32"))]
                let _ = event;
            },
            div { class: "astryx-context-menu__handle", "aria-hidden": "true", hidden: true }
            h3 { id: "{id}-title", class: "astryx-context-menu__title", hidden: true }
            ContextMenuRows { content: rows }
        }
    }
}

impl ContextMenuProps {
    /// Render the trigger as an inline span rather than the default block div.
    pub const INLINE_TRIGGER: ContextMenuTriggerAs = ContextMenuTriggerAs::Span;
}

#[component]
fn ContextMenuRows(content: Element) -> Element {
    use_context_provider(|| SubMenuRegions::Suppressed);
    content
}
