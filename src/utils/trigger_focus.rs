//! Adapted from Astryx `utils/triggerFocus.ts`. See `THIRD_PARTY_NOTICES.md`.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Reflect;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element, EventTarget};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DescendantFocusRule {
    TabIndex,
    EnabledControl,
    ContentEditable,
}

impl DescendantFocusRule {
    pub(super) fn for_trigger(has_tab_index: bool, tag: &str) -> Self {
        if has_tab_index {
            return Self::TabIndex;
        }
        if matches!(tag, "A" | "BUTTON" | "INPUT" | "SELECT" | "TEXTAREA") {
            return Self::EnabledControl;
        }
        Self::ContentEditable
    }
}

/// Evaluate descendant focus eligibility at event time, not at attachment.
#[cfg(target_arch = "wasm32")]
pub(crate) fn is_focusable_trigger(element: &Element) -> bool {
    match DescendantFocusRule::for_trigger(element.has_attribute("tabindex"), &element.tag_name()) {
        DescendantFocusRule::TabIndex => property(element, "tabIndex")
            .is_some_and(|value| value.as_f64().is_some_and(|tab_index| tab_index >= 0.0)),
        DescendantFocusRule::EnabledControl => {
            !property(element, "disabled").is_some_and(|value| !value.is_falsy())
        }
        DescendantFocusRule::ContentEditable => {
            property(element, "isContentEditable").is_some_and(|value| !value.is_falsy())
        }
    }
}

/// Count direct focus regardless of focusability, otherwise apply the trigger
/// rule. The caller decides whether the event belongs to this trigger.
#[cfg(target_arch = "wasm32")]
pub(crate) fn is_focus_on_trigger(target: Option<&EventTarget>, trigger: &Element) -> bool {
    target.is_some_and(|target| {
        let trigger_target: &EventTarget = trigger.as_ref();
        target == trigger_target
    }) || is_focusable_trigger(trigger)
}

#[cfg(target_arch = "wasm32")]
fn property(element: &Element, name: &str) -> Option<JsValue> {
    Reflect::get(element.as_ref(), &JsValue::from_str(name)).ok()
}
