//! Private reduced-motion marks from Meta Astryx.
//! Source pin: 476a3153417dbf75c565f7df05b0784e94ddd59e.

#[cfg(target_arch = "wasm32")]
use dioxus::core::AttributeValue;
use dioxus::prelude::Attribute;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;
#[cfg(target_arch = "wasm32")]
use web_sys::Element;

const REDUCED_MOTION: &str = "data-astryx-reduced-motion";

/// Keep the attribute name with its original private-attribute owner.
pub(crate) fn reduced_motion_mark_props(is_marked: bool) -> Vec<Attribute> {
    if is_marked {
        vec![Attribute::new(REDUCED_MOTION, "", None, false)]
    } else {
        Vec::new()
    }
}

/// Root themes mark `<html>` so portaled layers inherit the same preference.
#[cfg(target_arch = "wasm32")]
pub(crate) fn set_root_reduced_motion_mark(root: &Element, is_marked: bool) -> Result<(), JsValue> {
    let Some(attribute) = reduced_motion_mark_props(is_marked).into_iter().next() else {
        return root.remove_attribute(REDUCED_MOTION);
    };
    let AttributeValue::Text(value) = attribute.value else {
        return Err(JsValue::from_str(
            "Reduced-motion mark property must contain text",
        ));
    };
    root.set_attribute(attribute.name, &value)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn theme_reduces_motion(element: Option<&Element>) -> bool {
    element.is_some_and(|element| {
        element
            .closest(&format!("[{REDUCED_MOTION}]"))
            .ok()
            .flatten()
            .is_some()
    })
}

#[cfg(test)]
mod tests {
    use dioxus::core::AttributeValue;

    use super::{REDUCED_MOTION, reduced_motion_mark_props};

    #[test]
    fn only_a_marked_theme_supplies_the_empty_private_attribute() {
        assert!(reduced_motion_mark_props(false).is_empty());
        let attributes = reduced_motion_mark_props(true);
        assert_eq!(attributes.len(), 1);
        assert_eq!(attributes[0].name, REDUCED_MOTION);
        assert!(matches!(&attributes[0].value, AttributeValue::Text(value) if value.is_empty()));
    }
}
