use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Document, Element, HtmlElement, HtmlInputElement, MouseEvent as DomMouseEvent};

use super::{FOCUS_INPUT_TYPES, INTERACTIVE_SELECTORS, POPUP_TYPES, UseInputContainerOptions};
use crate::hooks::use_clickable_container::native::allows_activation;

pub(super) fn handle_click(options: UseInputContainerOptions, event: MouseEvent) {
    if options.is_disabled || !event.default_action_enabled() {
        return;
    }
    let data = event.data();
    let Some(native) = data.downcast::<DomMouseEvent>() else {
        return;
    };
    let (Some(root), Some(input)) = (
        mounted_element(options.container_ref),
        mounted_element(options.input_ref)
            .and_then(|element| element.dyn_into::<HtmlElement>().ok()),
    ) else {
        return;
    };
    let Some(target) = native
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
    else {
        return;
    };
    if native.button() != 0
        || native.default_prevented()
        || !root.contains(Some(&target))
        || input.contains(Some(&target))
        || target
            .closest("label,[contenteditable]:not([contenteditable=\"false\"])")
            .ok()
            .flatten()
            .is_some_and(|ancestor| ancestor != root && root.contains(Some(&ancestor)))
        || !allows_activation(native, &root, false)
        || !can_delegate(&root, &input)
    {
        return;
    }

    let Some(window) = root.owner_document().and_then(|doc| doc.default_view()) else {
        return;
    };
    // A forwarded click bubbles through the same Dioxus callback. Let that
    // callback return before re-entering it, without a timer delay.
    let native = native.clone();
    let action = Closure::once_into_js(move || {
        if !native.default_prevented() && can_delegate(&root, &input) {
            activate(&input);
        }
    });
    window.queue_microtask(action.unchecked_ref());
}

fn mounted_element(reference: ReadSignal<Option<MountedEvent>>) -> Option<Element> {
    reference
        .try_peek()
        .ok()?
        .as_ref()?
        .data()
        .downcast::<Element>()
        .cloned()
}

fn can_delegate(root: &Element, input: &HtmlElement) -> bool {
    root.is_connected()
        && &**input != root
        && root.contains(Some(input))
        && input
            .matches(":disabled,[aria-disabled=\"true\"]")
            .is_ok_and(|is_disabled| !is_disabled)
        && input
            .closest("[inert]")
            .is_ok_and(|ancestor| ancestor.is_none())
}

struct DescriptionBinding {
    document: Document,
    callback: Closure<dyn Fn(DomMouseEvent)>,
}

impl Drop for DescriptionBinding {
    fn drop(&mut self) {
        let _ = self
            .document
            .remove_event_listener_with_callback("click", self.callback.as_ref().unchecked_ref());
    }
}

fn description_click(root: &Element, input_id: &Option<String>, event: &DomMouseEvent) {
    let Some(input_id) = input_id else { return };
    if event.default_prevented() || event.button() != 0 || !root.is_connected() {
        return;
    }
    let Some(target) = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
    else {
        return;
    };
    if !root.contains(Some(&target)) {
        return;
    }
    let selector =
        format!("{INTERACTIVE_SELECTORS},label,[contenteditable]:not([contenteditable=\"false\"])");
    if target
        .closest(&selector)
        .ok()
        .flatten()
        .is_some_and(|nested| root.contains(Some(&nested)))
    {
        return;
    }
    let Some(document) = root.owner_document() else {
        return;
    };
    if document
        .get_selection()
        .ok()
        .flatten()
        .is_some_and(|selection| {
            !selection.is_collapsed()
                && selection
                    .anchor_node()
                    .is_some_and(|anchor| root.contains(Some(&anchor)))
        })
    {
        return;
    }
    let Some(control) = document.get_element_by_id(input_id) else {
        return;
    };
    if root.contains(Some(&control))
        || control.contains(Some(root))
        || control
            .matches(":disabled,[aria-disabled=\"true\"]")
            .unwrap_or(true)
        || control.closest("[inert]").ok().flatten().is_some()
    {
        return;
    }
    if let Some(control) = control.dyn_ref::<HtmlElement>() {
        activate(control);
    }
}

pub(super) fn use_description(
    marker: String,
    input_id: Option<String>,
) -> EventHandler<MountedEvent> {
    let latest_id = use_hook(|| Rc::new(RefCell::new(input_id.clone())));
    let configured = latest_id.clone();
    use_effect(use_reactive(&input_id, move |next| {
        configured.replace(next);
    }));
    let binding = use_hook(|| Rc::new(RefCell::new(None::<DescriptionBinding>)));
    let cleanup = binding.clone();
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });
    use_callback(move |event: MountedEvent| {
        let previous = binding.borrow_mut().take();
        drop(previous);
        let data = event.data();
        let Some(root) = data
            .downcast::<Element>()
            .filter(|root| {
                root.get_attribute("data-astryx-input-description")
                    .as_deref()
                    == Some(marker.as_str())
            })
            .cloned()
        else {
            return;
        };
        let Some(document) = root.owner_document() else {
            return;
        };
        let current_id = latest_id.clone();
        let callback = Closure::<dyn Fn(DomMouseEvent)>::new(move |event| {
            // This native document listener runs after the caller-owned Dioxus
            // click callback, so preventDefault still cancels forwarding.
            let input_id = current_id.borrow().clone();
            description_click(&root, &input_id, &event);
        });
        if document
            .add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())
            .is_ok()
        {
            binding.replace(Some(DescriptionBinding { document, callback }));
        }
    })
}

fn activate(input: &HtmlElement) {
    let is_popup = input.get_attribute("role").as_deref() == Some("combobox")
        || input
            .get_attribute("aria-haspopup")
            .is_some_and(|kind| POPUP_TYPES.contains(&kind.as_str()));
    let is_text_input = input
        .dyn_ref::<HtmlInputElement>()
        .is_some_and(|input| FOCUS_INPUT_TYPES.contains(&input.type_().as_str()));
    if !is_popup && (is_text_input || input.tag_name() == "TEXTAREA") {
        let _ = input.focus();
    } else {
        input.click();
    }
}
