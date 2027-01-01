use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, EventTarget, FocusEvent as DomFocusEvent, HtmlElement};

use crate::utils::focus_outline::{FOCUS_OUTLINE_PARTS, FOCUS_OUTLINE_PARTS_NONE};
use crate::utils::merge_refs::MountedRef;

use super::{IndicatorFocusProps, UseIndicatorFocusRing, UseIndicatorFocusRingOptions};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";
const OUTLINE_PROPERTIES: [&str; 4] = [
    "outline-width",
    "outline-style",
    "outline-color",
    "outline-offset",
];

#[wasm_bindgen]
extern "C" {
    type NativeTarget;

    // Namespace checks also accept HTML elements from the owner's iframe.
    // A global instanceof check would reject those otherwise valid elements.
    #[wasm_bindgen(method, getter, structural, js_name = namespaceURI)]
    fn namespace(this: &NativeTarget) -> Option<String>;
}

fn html_target(target: EventTarget) -> Option<HtmlElement> {
    (target
        .unchecked_ref::<NativeTarget>()
        .namespace()
        .as_deref()
        == Some(HTML_NAMESPACE))
    .then(|| target.unchecked_into::<HtmlElement>())
}

fn indicator(container: &DomElement) -> Option<HtmlElement> {
    container.owner_document()?.default_view()?;
    let child = container.first_element_child()?;
    (child.namespace_uri().as_deref() == Some(HTML_NAMESPACE))
        .then(|| child.unchecked_into::<HtmlElement>())
}

fn apply(target: &HtmlElement, parts: &[(&str, &str); 4]) {
    let style = target.style();
    for (property, (_, value)) in OUTLINE_PROPERTIES.into_iter().zip(parts) {
        let _ = style.set_property(property, value);
    }
}

fn clear_painted(painted: &RefCell<Option<HtmlElement>>) {
    let previous = painted.borrow_mut().take();
    if let Some(previous) = previous {
        apply(&previous, &FOCUS_OUTLINE_PARTS_NONE);
    }
}

pub(super) fn use_focus_ring(
    container_ref: MountedRef,
    options: UseIndicatorFocusRingOptions,
) -> UseIndicatorFocusRing {
    let painted = use_hook(|| Rc::new(RefCell::new(None::<HtmlElement>)));
    let cleanup = painted.clone();
    use_drop(move || clear_painted(&cleanup));

    let focus_ref = container_ref.clone();
    let focus_painted = painted.clone();
    let on_focus = use_callback(move |event: FocusEvent| {
        if options.is_disabled {
            return;
        }
        let Some(mounted) = focus_ref.get() else {
            return;
        };
        let Some(container) = mounted.downcast::<DomElement>() else {
            return;
        };
        let Some(data) = event.data().downcast::<DomFocusEvent>().cloned() else {
            return;
        };
        let Some(target) = data.target().and_then(html_target) else {
            return;
        };
        if !target.matches(":focus-visible").unwrap_or(false) {
            return;
        }
        let Some(child) = indicator(container) else {
            return;
        };
        apply(&child, &FOCUS_OUTLINE_PARTS);
        let previous = focus_painted.borrow_mut().replace(child.clone());
        if let Some(previous) = previous
            && previous != child
        {
            apply(&previous, &FOCUS_OUTLINE_PARTS_NONE);
        }
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        clear_painted(&painted);
        if let Some(mounted) = container_ref.get()
            && let Some(container) = mounted.downcast::<DomElement>()
            && let Some(child) = indicator(container)
        {
            apply(&child, &FOCUS_OUTLINE_PARTS_NONE);
        }
    });
    UseIndicatorFocusRing {
        focus_props: IndicatorFocusProps { on_focus, on_blur },
    }
}
