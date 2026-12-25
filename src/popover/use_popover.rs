#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element;

#[cfg(target_arch = "wasm32")]
use super::browser::{Controller, Presentation};
#[cfg(target_arch = "wasm32")]
use crate::layer::use_layer_depth;

pub(crate) fn use_popover(
    id: String,
    is_open: Option<bool>,
    on_open_change: Option<EventHandler<bool>>,
) -> (bool, EventHandler<bool>, EventHandler<MountedEvent>) {
    use_popover_runtime(id, is_open, on_open_change, false)
}

pub(crate) fn use_popover_runtime(
    id: String,
    is_open: Option<bool>,
    on_open_change: Option<EventHandler<bool>>,
    is_component: bool,
) -> (bool, EventHandler<bool>, EventHandler<MountedEvent>) {
    let mut local = use_signal(|| false);
    let open = is_open.unwrap_or_else(|| *local.read());
    let request = use_callback(move |next| {
        if next != open {
            if is_open.is_none() {
                local.set(next);
            }
            if let Some(handler) = on_open_change {
                handler.call(next);
            }
        }
    });
    #[cfg(target_arch = "wasm32")]
    let mount = {
        let depth = use_layer_depth();
        let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
        let cleanup = controller.clone();
        use_drop(move || {
            let previous = cleanup.borrow_mut().take();
            drop(previous);
        });
        let configured = controller.clone();
        use_effect(use_reactive((&depth,), move |(depth,)| {
            if let Some(controller) = configured.borrow().as_ref() {
                controller.set_depth(depth);
            }
        }));
        use_callback(move |event: MountedEvent| {
            let previous = controller.borrow_mut().take();
            drop(previous);
            let Some(panel) = event.data().downcast::<Element>().cloned() else {
                return;
            };
            let presentation = if is_component {
                Presentation::Component
            } else {
                Presentation::Hook
            };
            let mounted = Controller::mount(panel, &id, presentation, depth, request);
            *controller.borrow_mut() = mounted;
        })
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mount = {
        let _ = (id, is_component);
        use_callback(|_: MountedEvent| {})
    };
    (open, request, mount)
}
