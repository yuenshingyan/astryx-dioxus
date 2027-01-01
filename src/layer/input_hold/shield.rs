use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsError, JsValue};
use web_sys::js_sys::Function;
use web_sys::{CssStyleDeclaration, Element, Event, HtmlElement, Window};

use crate::utils::input_stream::{get_down_presses, get_last_mouse_point};
use crate::utils::touch_end_mark::mark_touch_end_cancelled;

use super::REGISTRY;
use super::policy::clip_path;

const SWALLOWED: &[&str] = &[
    "pointerdown",
    "pointerup",
    "touchstart",
    "touchend",
    "mousedown",
    "mouseup",
    "click",
    "contextmenu",
];

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type Popover;

    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show_popover(this: &Popover) -> Result<(), JsValue>;
}

pub(super) struct Shield {
    element: HtmlElement,
    style: CssStyleDeclaration,
    handler: Closure<dyn Fn(Event)>,
    pub(super) is_full: bool,
    pub(super) press_openings: Vec<i32>,
}

impl Shield {
    pub(super) fn new(layer: &Element, is_full: bool, is_mouse: bool) -> Result<Self, JsValue> {
        let doc = layer
            .owner_document()
            .ok_or_else(|| JsError::new("Input shield requires an owner document"))?;
        // createElement("div") in this document gives an HTML element without a
        // realm-local instanceof check (a layer may be in an iframe).
        let element: HtmlElement = doc.create_element("div")?.unchecked_into();
        if is_full {
            element.set_attribute("popover", "manual")?;
        }
        element.set_attribute("aria-hidden", "true")?;
        let style = element.style();
        for (key, value) in [
            ("position", if is_full { "fixed" } else { "absolute" }),
            ("inset", "0"),
            ("width", if is_full { "100vw" } else { "100%" }),
            ("height", if is_full { "100vh" } else { "100%" }),
            ("z-index", if is_full { "auto" } else { "2147483647" }),
            ("max-width", "none"),
            ("max-height", "none"),
            ("margin", "0"),
            ("padding", "0"),
            ("border", "0"),
            ("background", "transparent"),
            ("overflow", "hidden"),
            ("touch-action", "pinch-zoom"),
            ("pointer-events", if is_mouse { "none" } else { "auto" }),
            ("visibility", "visible"),
        ] {
            style.set_property(key, value)?;
        }
        let shield = Self {
            element,
            style,
            handler: Closure::own_aborting(|event: Event| {
                // Canceling touchstart would also disable the page's pinch zoom.
                if event.cancelable() && event.type_() != "touchstart" {
                    if event.type_() == "touchend" {
                        mark_touch_end_cancelled();
                    }
                    event.prevent_default();
                }
                event.stop_propagation();
            }),
            is_full,
            press_openings: Vec::new(),
        };
        for kind in SWALLOWED {
            shield.element.add_event_listener_with_callback_and_bool(
                kind,
                shield.callback(),
                true,
            )?;
        }
        layer.append_child(&shield.element)?;
        REGISTRY.with(|registry| registry.shields.set(shield.element.as_ref(), &doc));
        Ok(shield)
    }

    pub(super) fn top_layer_target(&self) -> Option<Element> {
        self.is_full.then(|| self.element.clone().unchecked_into())
    }

    pub(super) fn show_top_layer(element: &Element) {
        // The fixed cover is still usable when the Popover API is unavailable.
        let _ = element.unchecked_ref::<Popover>().show_popover();
    }

    pub(super) fn capture_pointer(&self, id: i32) {
        // A trusted pointer can still have ended before capture is possible.
        let _ = self.element.set_pointer_capture(id);
    }

    pub(super) fn follow_pointer(&self, is_mouse: bool, view: &Window) {
        self.set_hit_testing(!is_mouse);
        self.update_openings(view);
    }

    pub(super) fn update_openings(&self, view: &Window) {
        let mouse = get_last_mouse_point(view);
        let takes_hits = self.style.get_property_value("pointer-events").as_deref() != Ok("none");
        if !takes_hits {
            let _ = self.style.remove_property("clip-path");
        } else if self.is_full {
            let down = get_down_presses(view);
            let presses = self.press_openings.iter().filter_map(|&id| {
                down.iter()
                    .find_map(|&(candidate, point)| (candidate == f64::from(id)).then_some(point))
            });
            let points = mouse
                .into_iter()
                .chain(presses)
                .map(|point| (point.x, point.y));
            if let Some(path) = clip_path(points) {
                let _ = self.style.set_property("clip-path", &path);
            } else {
                let _ = self.style.remove_property("clip-path");
            }
        } else if mouse.is_some() {
            // An absolute shield moves with the entrance and cannot keep a
            // viewport-space opening aligned with the last mouse position.
            self.set_hit_testing(false);
        }
    }

    fn set_hit_testing(&self, takes_hits: bool) {
        let value = if takes_hits { "auto" } else { "none" };
        if self.style.get_property_value("pointer-events").as_deref() != Ok(value) {
            let _ = self.style.set_property("pointer-events", value);
        }
    }

    fn callback(&self) -> &Function {
        self.handler.as_ref().unchecked_ref()
    }
}

impl Drop for Shield {
    fn drop(&mut self) {
        REGISTRY.with(|registry| registry.shields.delete(self.element.as_ref()));
        for kind in SWALLOWED {
            let _ = self.element.remove_event_listener_with_callback_and_bool(
                kind,
                self.callback(),
                true,
            );
        }
        // Removing the node also removes it from the top layer and releases
        // native pointer capture. The press tracker outlives the shield.
        self.element.remove();
    }
}
