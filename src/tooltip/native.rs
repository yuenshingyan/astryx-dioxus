use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Reflect, Set, WeakMap};
use web_sys::{CssStyleDeclaration, Document, Element, EventTarget, Node, Window};

use crate::layer::anchor_name::{add_anchor_name, remove_anchor_name};
use crate::layer::popover_operations::run_popover_operation;
use crate::utils::shared_realm::{realm_value, shared_key};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type NativeTooltip;
    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show(this: &NativeTooltip) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = hidePopover)]
    fn hide(this: &NativeTooltip) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativeTooltip) -> JsValue;
    type Css;
    #[wasm_bindgen(method, structural, catch)]
    fn supports(this: &Css, condition: &str) -> Result<bool, JsValue>;
}

fn tooltip_stack(document: &Document) -> Set<Element> {
    let stacks = realm_value(
        &shared_key("tooltip/open-tooltips", 1),
        WeakMap::<Document, Set<Element>>::new_typed,
        |value| value.dyn_into().ok(),
    );
    stacks.get_checked(document).unwrap_or_else(|| {
        let stack = Set::<Element>::new_typed();
        stacks.set(document, &stack);
        stack
    })
}

pub(super) fn top_open(tip: &Element) -> bool {
    let Some(document) = tip.owner_document() else {
        return false;
    };
    let stack = tooltip_stack(&document);
    let mut top = None;
    for value in Array::from(stack.as_ref()).iter() {
        let candidate: Element = value.unchecked_into();
        if candidate.owner_document().as_ref() == Some(&document)
            && candidate.is_connected()
            && is_open(&candidate)
        {
            top = Some(candidate);
        } else {
            stack.delete(&candidate);
        }
    }
    top.as_ref() == Some(tip)
}

pub(super) fn track_open(tip: &Element, is_open: bool) {
    if let Some(document) = tip.owner_document() {
        let stack = tooltip_stack(&document);
        if is_open {
            stack.add(tip);
        } else {
            stack.delete(tip);
        }
    }
}

pub(super) fn is_open(tip: &Element) -> bool {
    tip.matches(":popover-open").unwrap_or(false)
}

pub(super) fn show(tip: &Element) -> bool {
    let show = || tip.unchecked_ref::<NativeTooltip>().show();
    let result = if let Some(doc) = tip.owner_document() {
        run_popover_operation(&doc, show)
    } else {
        show()
    };
    result.is_ok() && is_open(tip)
}

pub(super) fn hide(tip: &Element) {
    if is_open(tip) {
        let hide = || tip.unchecked_ref::<NativeTooltip>().hide();
        let _ = if let Some(doc) = tip.owner_document() {
            run_popover_operation(&doc, hide)
        } else {
            hide()
        };
    }
}

pub(super) fn inline_style(element: &Element) -> Option<CssStyleDeclaration> {
    Reflect::get(element.as_ref(), &"style".into())
        .ok()?
        .dyn_into()
        .ok()
}

pub(super) fn css(style: &CssStyleDeclaration, name: &str) -> String {
    style.get_property_value(name).unwrap_or_default()
}

pub(super) fn copy_theme(source: &Element, tip: &Element, properties: &[&str]) {
    if let Some(view) = source
        .owner_document()
        .and_then(|document| document.default_view())
        && let Ok(Some(from)) = view.get_computed_style(source)
        && let Some(to) = inline_style(tip)
    {
        for name in properties {
            let _ = to.set_property(name, &css(&from, name));
        }
    }
}

pub(super) fn supports_anchors(view: &Window) -> bool {
    Reflect::get(view.as_ref(), &"CSS".into())
        .ok()
        .filter(JsValue::is_object)
        .is_some_and(|css| {
            let css = css.unchecked_ref::<Css>();
            css.supports("position-area: self-inline-start")
                .unwrap_or(false)
                && css.supports("position-anchor: --probe").unwrap_or(false)
        })
}

pub(super) fn anchor_name(anchor: &Element, name: &str, should_add: bool) {
    let Some(style) = inline_style(anchor) else {
        return;
    };
    if should_add {
        let _ = add_anchor_name(&style, name);
    } else {
        let _ = remove_anchor_name(&style, name);
    }
}

pub(super) fn description(anchor: &Element, id: &str, should_add: bool) -> bool {
    let existing = anchor.get_attribute("aria-describedby").unwrap_or_default();
    let ids = existing.split_whitespace();
    if ids.clone().any(|item| item == id) == should_add {
        return false;
    }
    let mut ids: Vec<_> = ids.filter(|item| *item != id).collect();
    if should_add {
        ids.push(id);
    }
    if ids.is_empty() {
        let _ = anchor.remove_attribute("aria-describedby");
    } else {
        let _ = anchor.set_attribute("aria-describedby", &ids.join(" "));
    }
    true
}

pub(super) fn event_node(target: Option<EventTarget>) -> Option<Node> {
    target?.dyn_into().ok()
}

fn number(value: &JsValue, name: &str) -> f64 {
    Reflect::get(value, &JsValue::from_str(name))
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or_default()
}

struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

fn bounds(element: &Element) -> Bounds {
    let rect = element.unchecked_ref::<NativeTooltip>().bounds();
    Bounds {
        left: number(&rect, "left"),
        top: number(&rect, "top"),
        right: number(&rect, "right"),
        bottom: number(&rect, "bottom"),
        width: number(&rect, "width"),
        height: number(&rect, "height"),
    }
}

pub(super) fn overlaps(trigger: &Element, tip: &Element) -> bool {
    let trigger = bounds(trigger);
    let tip = bounds(tip);
    tip.left < trigger.right
        && tip.right > trigger.left
        && tip.top < trigger.bottom
        && tip.bottom > trigger.top
}

pub(super) fn position_fallback(
    trigger: &Element,
    tip: &Element,
    placement: &str,
    alignment: &str,
    gap: f64,
) {
    if !trigger.is_connected() || !tip.is_connected() {
        return;
    }
    let Some(view) = tip.owner_document().and_then(|doc| doc.default_view()) else {
        return;
    };
    let Some(style) = inline_style(tip) else {
        return;
    };
    let root = bounds(trigger);
    let tip_box = bounds(tip);
    let viewport = Reflect::get(view.as_ref(), &"visualViewport".into()).unwrap_or(JsValue::NULL);
    let left = number(&viewport, "offsetLeft");
    let top = number(&viewport, "offsetTop");
    let width = if viewport.is_object() {
        number(&viewport, "width")
    } else {
        number(view.as_ref(), "innerWidth")
    };
    let height = if viewport.is_object() {
        number(&viewport, "height")
    } else {
        number(view.as_ref(), "innerHeight")
    };
    let above = root.top - tip_box.height - gap;
    let below = root.bottom + gap;
    let is_rtl = view
        .get_computed_style(tip)
        .ok()
        .flatten()
        .is_some_and(|style| css(&style, "direction") == "rtl");
    let mut x = root.left + (root.width - tip_box.width) / 2.0;
    let mut y = if above >= top + 4.0 { above } else { below };
    if placement == "below" {
        y = if below + tip_box.height <= top + height - 4.0 {
            below
        } else {
            above
        };
    }
    if matches!(placement, "start" | "end") {
        let before = root.left - tip_box.width - gap;
        let after = root.right + gap;
        x = if (placement == "start") != is_rtl {
            if before >= left + 4.0 { before } else { after }
        } else if after + tip_box.width <= left + width - 4.0 {
            after
        } else {
            before
        };
        y = match alignment {
            "start" => root.top,
            "end" => root.bottom - tip_box.height,
            _ => root.top + (root.height - tip_box.height) / 2.0,
        };
    } else if alignment != "center" {
        x = if (alignment == "start") != is_rtl {
            root.left
        } else {
            root.right - tip_box.width
        };
    }
    let _ = style.set_property(
        "left",
        &format!(
            "{}px",
            x.min(left + width - tip_box.width - 4.0).max(left + 4.0)
        ),
    );
    let _ = style.set_property(
        "top",
        &format!(
            "{}px",
            y.min(top + height - tip_box.height - 4.0).max(top + 4.0)
        ),
    );
}

pub(super) struct IntentTimer {
    view: Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl IntentTimer {
    pub(super) fn new(
        view: &Window,
        delay: i32,
        callback: impl FnOnce() + 'static,
    ) -> Option<Self> {
        let callback = Closure::once_aborting(callback);
        let handle = view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay,
            )
            .ok()?;
        Some(Self {
            view: view.clone(),
            handle,
            _callback: callback,
        })
    }
}

impl Drop for IntentTimer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}
