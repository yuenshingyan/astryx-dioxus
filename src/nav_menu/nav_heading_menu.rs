#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::nav_menu_context::{
    NavHeadingCloseContext, NavHeadingDismissContext, NavHeadingMenuContext, NavHeadingMenuSettings,
};
use crate::{ElementSize, SizeValue, UseMenuPressOptions, use_menu_press};
#[cfg(target_arch = "wasm32")]
use crate::{UseTypeaheadOptions, use_typeahead};

#[cfg(target_arch = "wasm32")]
use super::browser::Controller;
#[cfg(target_arch = "wasm32")]
use super::keyboard::{call_key_down, use_key_down_capture};

/// Groups navigation rows with keyboard movement, buffered typeahead, and press selection.
/// Disabled rows remain reachable by keyboard without activating. Heading-owned
/// callbacks dismiss the containing surface according to its selection policy.
#[component]
pub fn NavHeadingMenu(
    children: Element,
    #[props(default)] size: ElementSize,
    #[props(default)] min_width: Option<SizeValue>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    /// Native keyboard handler; prevent default to cancel menu handling.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Web capture-phase handler; prevent default to cancel menu handling before descendants run.
    #[props(default)]
    onkeydown_capture: Option<EventHandler<KeyboardEvent>>,
    /// Mounted ref to the menu root.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = div, extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let close_menu = try_consume_context::<Signal<NavHeadingCloseContext>>()
        .and_then(|context| context.read().0);
    let dismiss_menu = try_consume_context::<Signal<NavHeadingDismissContext>>()
        .and_then(|context| context.read().0);
    let settings = NavHeadingMenuSettings { size, close_menu };
    let NavHeadingMenuContext(mut inherited) = use_context_provider(NavHeadingMenuContext::empty);
    if *inherited.peek() != Some(settings) {
        inherited.set(Some(settings));
    }
    let mut press_options = UseMenuPressOptions::new("[role=menuitem]:not([aria-disabled=true])");
    press_options.on_dismiss = close_menu.or(dismiss_menu);
    let menu_press = use_menu_press(press_options);
    let owner = current_scope_id().0.to_string();
    #[cfg(target_arch = "wasm32")]
    let capture_mounted = use_key_down_capture(&owner, onkeydown_capture);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = onkeydown_capture;
    #[cfg(target_arch = "wasm32")]
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    #[cfg(target_arch = "wasm32")]
    let typeahead = {
        if let Some(current) = controller.borrow().as_ref() {
            current.configure(close_menu);
        }
        let labels = controller.clone();
        let get_item_labels = use_callback(move |()| {
            labels
                .borrow()
                .as_ref()
                .map(Controller::labels)
                .unwrap_or_default()
        });
        let items = controller.clone();
        let on_match = use_callback(move |index| {
            let item = items
                .borrow()
                .as_ref()
                .and_then(|controller| controller.item(index));
            if let Some(item) = item {
                let _ = item.focus();
            }
        });
        let current = controller.clone();
        let get_current_index = use_callback(move |()| {
            current
                .borrow()
                .as_ref()
                .map_or(-1, Controller::current_index)
        });
        let mut options = UseTypeaheadOptions::new(get_item_labels, on_match);
        options.get_current_index = Some(get_current_index);
        let typeahead = use_typeahead(options);
        let cleanup = controller.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));
        typeahead
    };
    let style = if let Some(width) = min_width {
        format!("{style};min-width:{}", width.as_css()?)
    } else {
        style
    };
    let pointer_handlers: Vec<_> = attributes
        .iter()
        .filter_map(|attribute| match (attribute.name, &attribute.value) {
            ("onpointerdown", AttributeValue::Listener(handler)) => Some(handler.clone()),
            _ => None,
        })
        .collect();
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "role"
                    | "data-size"
                    | "data-astryx-nav-menu-owner"
                    | "data-astryx-menu-press"
                    | "data-astryx-nav-menu-overflow"
                    | "onkeydown"
                    | "onkeydown_capture"
                    | "onpointerdown"
                    | "onmounted"
            )
        })
        .collect();
    #[cfg(target_arch = "wasm32")]
    let pointer_press = menu_press.clone();
    rsx! {
        div { class: "astryx-nav-heading-menu {class}", style: (!style.is_empty()).then_some(style), role: "menu",
            "data-size": size.as_str(), "data-astryx-nav-menu-owner": owner.clone(),
            "data-astryx-menu-press": "",
            onkeydown: move |event| {
                #[cfg(target_arch = "wasm32")]
                call_key_down(onkeydown, event);
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(handler) = onkeydown { handler.call(event); }
            },
            onpointerdown: move |event| {
                for handler in &pointer_handlers {
                    handler.call(event.clone().into_any());
                }
                #[cfg(target_arch = "wasm32")]
                pointer_press.on_items_pointer_down(&event);
            },
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                {
                    drop(controller.borrow_mut().take());
                    capture_mounted.call(event.clone());
                    let mounted = event.data().downcast::<web_sys::Element>().cloned()
                        .and_then(|root| Controller::mount(root, typeahead, close_menu));
                    *controller.borrow_mut() = mounted;
                }
                menu_press.bind_items(event.clone());
                if let Some(handler) = onmounted { handler.call(event); }
            },
            ..attributes, {children}
        }
    }
}
