use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Element, HtmlElement, HtmlInputElement, MouseEvent as DomMouseEvent};

use super::{FOCUS_INPUT_TYPES, POPUP_TYPES, UseInputContainerOptions};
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
