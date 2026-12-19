use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{closure::Closure, prelude::wasm_bindgen};
use web_sys::Element as DomElement;

use super::{UseFocusTrap, UseFocusTrapOptions};
use crate::layer::{link_layer_dismissal_modules, use_layer_depth};

#[wasm_bindgen(module = "/src/hooks/use_focus_trap/dom.js")]
extern "C" {
    type FocusTrapController;

    #[wasm_bindgen(constructor)]
    fn new(root: &DomElement, on_escape: &Closure<dyn Fn()>) -> FocusTrapController;
    #[wasm_bindgen(method, js_name = setOptions)]
    fn set_options(this: &FocusTrapController, is_active: bool, has_escape: bool, depth: usize);
    #[wasm_bindgen(method, js_name = focusFirst)]
    fn focus_first(this: &FocusTrapController) -> bool;
}

pub(super) fn use_controller(options: UseFocusTrapOptions) -> UseFocusTrap {
    use_hook(link_layer_dismissal_modules);
    let on_escape = use_callback(move |()| {
        if let Some(callback) = options.on_escape {
            callback.call(());
        }
    });
    let escape_bridge = use_hook(|| Rc::new(Closure::<dyn Fn()>::new(move || on_escape.call(()))));
    let mounted = use_hook(|| Rc::new(RefCell::new(None::<Rc<FocusTrapController>>)));
    let config = (
        options.is_active,
        options.on_escape.is_some(),
        use_layer_depth(),
    );

    let binding = mounted.clone();
    let container_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        let old = binding.borrow_mut().take();
        if let Some(old) = old {
            old.set_options(false, false, 0);
        }
        let dom = Rc::new(FocusTrapController::new(root, &escape_bridge));
        dom.set_options(config.0, config.1, config.2);
        *binding.borrow_mut() = Some(dom);
    });

    let configured = mounted.clone();
    use_effect(use_reactive(
        &config,
        move |(is_active, has_escape, depth)| {
            let dom = configured.borrow().clone();
            if let Some(dom) = dom {
                dom.set_options(is_active, has_escape, depth);
            }
        },
    ));

    let cleanup = mounted.clone();
    use_drop(move || {
        let dom = cleanup.borrow_mut().take();
        if let Some(dom) = dom {
            dom.set_options(false, false, 0);
        }
    });

    let focus_first = use_callback(move |()| {
        let dom = mounted.borrow().clone();
        dom.is_some_and(|dom| {
            // Capture the opener even if the caller runs before our post-render effect.
            dom.set_options(config.0, config.1, config.2);
            dom.focus_first()
        })
    });

    UseFocusTrap {
        container_ref,
        focus_first,
    }
}
