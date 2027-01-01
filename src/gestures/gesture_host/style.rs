use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::utils::selection_lock::style_of;

use super::super::touch_action::intersect_touch_action;
use super::super::touch_action_rule::{
    TOUCH_ACTION_ATTRIBUTE, mark_touch_action, unmark_touch_action,
};

pub(super) struct TouchActionStyle {
    element: Element,
    saved: String,
    priority: String,
    mark: Option<String>,
    author: String,
}

impl TouchActionStyle {
    pub(super) fn new(element: &Element) -> Result<Self, JsValue> {
        let style = style_of(element)
            .ok_or_else(|| JsValue::from_str("Pan target has no inline style declaration"))?;
        let saved = style.get_property_value("touch-action")?;
        let priority = style.get_property_priority("touch-action");
        // Read before marking: neither our own inline value nor reset rule can
        // be mistaken for an author restriction, including CSS-wide keywords.
        let author = element
            .owner_document()
            .and_then(|doc| doc.default_view())
            .map(|view| view.get_computed_style(element))
            .transpose()?
            .flatten()
            .map(|style| style.get_property_value("touch-action"))
            .transpose()?
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "auto".into());
        Ok(Self {
            element: element.clone(),
            saved,
            priority,
            author,
            mark: element.get_attribute(TOUCH_ACTION_ATTRIBUTE),
        })
    }

    pub(super) fn update(&self, derived: &str) -> Result<(), JsValue> {
        mark_touch_action(&self.element, derived)?;
        let style = style_of(&self.element)
            .ok_or_else(|| JsValue::from_str("Pan target lost its inline style declaration"))?;
        // Host restrictions are not optional, even when the original inline
        // restriction used !important; the exact priority is restored on detach.
        style.set_property_with_priority(
            "touch-action",
            &intersect_touch_action(derived, &self.author),
            &self.priority,
        )
    }
}

impl Drop for TouchActionStyle {
    fn drop(&mut self) {
        unmark_touch_action(&self.element);
        if let Some(mark) = &self.mark {
            let _ = self.element.set_attribute(TOUCH_ACTION_ATTRIBUTE, mark);
        }
        if let Some(style) = style_of(&self.element) {
            if self.saved.is_empty() {
                let _ = style.remove_property("touch-action");
            } else {
                let _ =
                    style.set_property_with_priority("touch-action", &self.saved, &self.priority);
            }
        }
    }
}
