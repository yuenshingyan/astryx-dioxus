use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure, prelude::wasm_bindgen, throw_val};
use web_sys::{Element as DomElement, HtmlElement, MouseEvent as DomMouseEvent};

use super::native::{
    allows_activation, delegate_action, has_interactive_ancestor, navigate, opens_new_tab,
    with_current_target,
};
use super::{ClickableContainerRef, UseClickableContainer, UseClickableContainerOptions};

#[wasm_bindgen(
    inline_js = "export function cancelRegisteredPress(root) { root.ownerDocument[Symbol.for('astryx.dioxus.button.runtime')]?.cancelPress(root); }"
)]
extern "C" {
    #[wasm_bindgen(js_name = cancelRegisteredPress)]
    fn cancel_registered_press(root: &DomElement);
}

pub(super) fn use_bindings(options: UseClickableContainerOptions) -> UseClickableContainer {
    let container_ref = options.container_ref.clone();
    let on_mounted = EventHandler::new(move |event: MountedEvent| {
        container_ref.mount(event);
        if let Some(root) = container_ref.element() {
            let _ = root.set_attribute("data-pressable-container", "true");
        }
    });
    let options = Rc::new(options);
    let mouse_options = options.clone();
    let pointer_options = options.clone();
    UseClickableContainer {
        on_mounted,
        on_click: EventHandler::new(move |event| click(&options, event)),
        on_mouse_up: EventHandler::new(move |event| mouse_up(&mouse_options, event)),
        on_pointer_down: EventHandler::new(move |event| pointer_down(&pointer_options, event)),
    }
}

fn click(options: &UseClickableContainerOptions, event: MouseEvent) {
    let data = event.data();
    let Some(native) = data.downcast::<DomMouseEvent>() else {
        return;
    };
    let Some(root) = options.container_ref.element() else {
        return;
    };
    if native.button() != 0 || !allows_activation(native, &root, options.is_disabled) {
        return;
    }
    if let Some(callback) = options.on_click {
        let event = event.clone();
        if let Err(err) = with_current_target(native.as_ref(), &root, move || callback.call(event))
        {
            throw_val(err);
        }
    }
    if !event.default_action_enabled() || native.default_prevented() {
        return;
    }

    let action = primary_element(options)
        .filter(|element| *element != root && root.contains(Some(element.as_ref())))
        .and_then(|element| element.dyn_into::<HtmlElement>().ok());
    let target = options.target.as_deref();
    match (options.href.as_deref(), action) {
        (Some(href), Some(action)) if !opens_new_tab(native, target) => {
            let native = native.clone();
            let href = href.to_owned();
            defer_activation(root, action, move |action| {
                navigate(&native, &href, None, Some(action))
            });
        }
        (Some(href), _) => navigate(native, href, target, None),
        (None, Some(action)) if options.on_click.is_none() => {
            event.stop_propagation();
            let native = native.clone();
            defer_activation(root, action, move |action| delegate_action(&native, action));
        }
        _ => {}
    }
}

// A new bubbling native click can reenter the same Dioxus EventHandler. Run
// only leaf activation after the original Dioxus dispatch has unwound. New-tab
// navigation stays synchronous so it keeps the original browser user gesture.
fn defer_activation(
    root: DomElement,
    action: HtmlElement,
    activate: impl FnOnce(&HtmlElement) + 'static,
) {
    if let Some(window) = root.owner_document().and_then(|doc| doc.default_view()) {
        let callback = Closure::once_into_js(move || {
            if root.is_connected() && root.contains(Some(action.as_ref())) {
                activate(&action);
            }
        });
        window.queue_microtask(callback.unchecked_ref());
    }
}

fn mouse_up(options: &UseClickableContainerOptions, event: MouseEvent) {
    let data = event.data();
    if let (Some(native), Some(href), Some(root)) = (
        data.downcast::<DomMouseEvent>(),
        options.href.as_deref(),
        options.container_ref.element(),
    ) && native.button() == 1
        && allows_activation(native, &root, options.is_disabled)
    {
        navigate(native, href, options.target.as_deref(), None);
    }
}

fn pointer_down(options: &UseClickableContainerOptions, event: PointerEvent) {
    if options.is_disabled {
        return;
    }
    let data = event.data();
    if let (Some(native), Some(root)) = (
        data.downcast::<web_sys::PointerEvent>(),
        options.container_ref.element(),
    ) && native.pointer_type() == "touch"
        && let Some(target) = native
            .target()
            .and_then(|target| target.dyn_into::<DomElement>().ok())
        && has_interactive_ancestor(&target, &root)
        && !primary_element(options).is_some_and(|action| action.contains(Some(target.as_ref())))
    {
        cancel_registered_press(&root);
    }
}

fn primary_element(options: &UseClickableContainerOptions) -> Option<DomElement> {
    options
        .interactive_ref
        .as_ref()
        .and_then(ClickableContainerRef::element)
}
