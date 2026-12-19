use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod dom {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{closure::Closure, prelude::wasm_bindgen};
    use web_sys::Element as DomElement;

    use crate::layer::link_layer_dismissal_modules;

    #[wasm_bindgen(module = "/src/dialog/dialog_dismissal.js")]
    extern "C" {
        type DialogDismissalController;
        #[wasm_bindgen(constructor)]
        fn new(root: &DomElement, request_close: &Closure<dyn Fn()>) -> DialogDismissalController;
        #[wasm_bindgen(method, js_name = setOptions)]
        fn set_options(
            this: &DialogDismissalController,
            is_open: bool,
            is_inline: bool,
            is_required: bool,
            depth: usize,
        );
        #[wasm_bindgen(method)]
        fn dispose(this: &DialogDismissalController);
    }

    pub(super) fn use_controller(
        config: (bool, bool, bool, usize),
        on_close: EventHandler<()>,
    ) -> EventHandler<MountedEvent> {
        use_hook(link_layer_dismissal_modules);
        let request_close = use_callback(move |()| on_close.call(()));
        let bridge = use_hook(|| Rc::new(Closure::<dyn Fn()>::new(move || request_close.call(()))));
        let mounted = use_hook(|| Rc::new(RefCell::new(None::<DialogDismissalController>)));
        let binding = mounted.clone();
        let container_ref = use_callback(move |event: MountedEvent| {
            let data = event.data();
            let Some(root) = data.downcast::<DomElement>() else {
                return;
            };
            if let Some(old) = binding.borrow_mut().take() {
                old.dispose();
            }
            let controller = DialogDismissalController::new(root, &bridge);
            controller.set_options(config.0, config.1, config.2, config.3);
            *binding.borrow_mut() = Some(controller);
        });
        let configured = mounted.clone();
        use_effect(use_reactive(&config, move |config| {
            if let Some(controller) = configured.borrow().as_ref() {
                controller.set_options(config.0, config.1, config.2, config.3);
            }
        }));
        use_drop(move || {
            if let Some(controller) = mounted.borrow_mut().take() {
                controller.dispose();
            }
        });
        container_ref
    }
}

pub(super) fn use_dialog_dismissal(
    is_open: bool,
    is_inline: bool,
    is_required: bool,
    depth: usize,
    on_close: EventHandler<()>,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        dom::use_controller((is_open, is_inline, is_required, depth), on_close)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (is_open, is_inline, is_required, depth, on_close);
        use_callback(|_| ())
    }
}
