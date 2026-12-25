// Adapted from Astryx Layer/useTouchTrigger.ts. See THIRD_PARTY_NOTICES.md.
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;
use web_sys::{Element, Node};

const DISABLED_TRIGGER: &str = ":disabled,[aria-disabled=\"true\"]";
const NATIVE_ACTION_TRIGGER: &str = "button,input,select,summary,textarea,a[href],area[href]";

/// Judges whether the given element already handles a tap in auto mode.
/// This checks the supplied element, not its ancestors; callers own that policy.
pub(crate) fn is_action_trigger(element: &Element) -> bool {
    if element.matches(DISABLED_TRIGGER).unwrap_or(false) {
        return false;
    }
    if let Some(role) = element
        .get_attribute("role")
        .filter(|role| !role.is_empty())
    {
        return matches!(
            role.as_str(),
            "button"
                | "checkbox"
                | "combobox"
                | "link"
                | "menuitem"
                | "menuitemcheckbox"
                | "menuitemradio"
                | "option"
                | "radio"
                | "searchbox"
                | "slider"
                | "spinbutton"
                | "switch"
                | "tab"
                | "textbox"
        );
    }
    if element.tag_name() == "LABEL" {
        return !has_disabled_label_control(element);
    }
    element.matches(NATIVE_ACTION_TRIGGER).unwrap_or(false)
        || property(element, "isContentEditable").as_bool() == Some(true)
}

/// Uses the native label/control association, including implicit labels and
/// controls disabled through a fieldset. Does not walk arbitrary descendants.
pub(crate) fn has_disabled_label_control(element: &Element) -> bool {
    if element.tag_name() != "LABEL" {
        return false;
    }
    let control = property(element, "control");
    // HTMLLabelElement.control is a nullable Element, including cross-realm nodes.
    if control.is_null() || control.is_undefined() {
        return false;
    }
    control
        .unchecked_into::<Element>()
        .matches(DISABLED_TRIGGER)
        .unwrap_or(false)
}

fn property(element: &Element, name: &str) -> JsValue {
    Reflect::get(element.as_ref(), &JsValue::from_str(name)).unwrap_or(JsValue::UNDEFINED)
}

/// Inputs used to dismiss a tap-open truncation surface. Pointer capture and
/// listener lifetime stay with the shared input-stream caller.
pub(crate) enum TruncationDismissal<'a> {
    Release(Option<&'a Node>),
    Cancel(Option<&'a Node>),
    Scroll,
}

impl TruncationDismissal<'_> {
    /// Evaluates a record already known to be a tap-open truncation tooltip.
    pub(crate) fn should_dismiss(&self, trigger: &Element, retained_tip: Option<&Element>) -> bool {
        match *self {
            Self::Scroll => true,
            Self::Release(target) => {
                !retained_tip.is_some_and(|tip| tip.contains(target)) && !trigger.contains(target)
            }
            Self::Cancel(target) => !retained_tip.is_some_and(|tip| tip.contains(target)),
        }
    }
}
