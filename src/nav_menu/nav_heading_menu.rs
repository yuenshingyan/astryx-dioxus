#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::{ElementSize, SizeValue};

#[cfg(target_arch = "wasm32")]
use super::browser::Controller;
#[cfg(target_arch = "wasm32")]
use super::keyboard::{call_key_down, use_key_down_capture};

#[derive(Clone, Copy)]
pub(super) struct NavHeadingMenuContext(pub Signal<ElementSize>);

/// Groups navigation menu rows and supplies keyboard movement and activation.
/// The enclosing surface remains responsible for opening and dismissing the menu.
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
    let NavHeadingMenuContext(mut inherited) =
        use_context_provider(|| NavHeadingMenuContext(Signal::new(size)));
    if *inherited.peek() != size {
        inherited.set(size);
    }
    let owner = current_scope_id().0.to_string();
    #[cfg(target_arch = "wasm32")]
    let capture_mounted = use_key_down_capture(&owner, onkeydown_capture);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = onkeydown_capture;
    #[cfg(target_arch = "wasm32")]
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    #[cfg(target_arch = "wasm32")]
    {
        let cleanup = controller.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));
    }
    let style = if let Some(width) = min_width {
        format!("{style};min-width:{}", width.as_css()?)
    } else {
        style
    };
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "role"
                    | "data-size"
                    | "data-astryx-nav-menu-owner"
                    | "onkeydown"
                    | "onkeydown_capture"
                    | "onmounted"
            )
        })
        .collect();
    rsx! {
        div { class: "astryx-nav-heading-menu {class}", style: (!style.is_empty()).then_some(style), role: "menu",
            "data-size": size.as_str(), "data-astryx-nav-menu-owner": owner.clone(),
            onkeydown: move |event| {
                #[cfg(target_arch = "wasm32")]
                call_key_down(onkeydown, event);
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(handler) = onkeydown { handler.call(event); }
            },
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                {
                    drop(controller.borrow_mut().take());
                    capture_mounted.call(event.clone());
                    let mounted = event.data().downcast::<web_sys::Element>().cloned().and_then(Controller::mount);
                    *controller.borrow_mut() = mounted;
                }
                if let Some(handler) = onmounted { handler.call(event); }
            },
            ..attributes, {children}
        }
    }
}
