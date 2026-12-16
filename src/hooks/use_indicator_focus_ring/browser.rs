use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, FocusEvent as DomFocusEvent, HtmlElement};

use crate::utils::focus_outline::{FOCUS_OUTLINE_PARTS, FOCUS_OUTLINE_PARTS_NONE};
use crate::utils::merge_refs::MountedRef;

use super::{IndicatorFocusProps, UseIndicatorFocusRing, UseIndicatorFocusRingOptions};

#[wasm_bindgen(module = "/src/hooks/use_indicator_focus_ring/browser.js")]
extern "C" {
    #[wasm_bindgen(js_name = paintIndicatorFocus)]
    fn paint_indicator_focus(
        container: &DomElement,
        event: &DomFocusEvent,
        parts: &[JsValue],
    ) -> Option<HtmlElement>;
    #[wasm_bindgen(js_name = clearIndicatorFocus)]
    fn clear_indicator_focus(container: &DomElement, parts: &[JsValue]) -> Option<HtmlElement>;
    #[wasm_bindgen(js_name = clearIndicatorTarget)]
    fn clear_indicator_target(target: &HtmlElement, parts: &[JsValue]);
}

struct OutlineParts {
    on: Vec<JsValue>,
    off: Vec<JsValue>,
}

fn js_parts(parts: &[(&str, &str)]) -> Vec<JsValue> {
    parts
        .iter()
        .flat_map(|(name, value)| [JsValue::from_str(name), JsValue::from_str(value)])
        .collect()
}

fn clear_painted(painted: &RefCell<Option<HtmlElement>>, parts: &[JsValue]) {
    let previous = painted.borrow_mut().take();
    if let Some(previous) = previous {
        clear_indicator_target(&previous, parts);
    }
}

pub(super) fn use_focus_ring(
    container_ref: MountedRef,
    options: UseIndicatorFocusRingOptions,
) -> UseIndicatorFocusRing {
    let parts = use_hook(|| {
        Rc::new(OutlineParts {
            on: js_parts(&FOCUS_OUTLINE_PARTS),
            off: js_parts(&FOCUS_OUTLINE_PARTS_NONE),
        })
    });
    let painted = use_hook(|| Rc::new(RefCell::new(None::<HtmlElement>)));
    let cleanup = painted.clone();
    let cleanup_parts = parts.clone();
    use_drop(move || clear_painted(&cleanup, &cleanup_parts.off));

    let focus_ref = container_ref.clone();
    let focus_painted = painted.clone();
    let focus_parts = parts.clone();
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
        let data = event.data();
        let Some(native) = data.downcast::<DomFocusEvent>() else {
            return;
        };
        let Some(target) = paint_indicator_focus(container, native, &focus_parts.on) else {
            return;
        };
        let previous = focus_painted.borrow_mut().replace(target.clone());
        if let Some(previous) = previous
            && previous != target
        {
            clear_indicator_target(&previous, &focus_parts.off);
        }
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        clear_painted(&painted, &parts.off);
        if let Some(mounted) = container_ref.get()
            && let Some(container) = mounted.downcast::<DomElement>()
        {
            clear_indicator_focus(container, &parts.off);
        }
    });
    UseIndicatorFocusRing {
        focus_props: IndicatorFocusProps { on_focus, on_blur },
    }
}
