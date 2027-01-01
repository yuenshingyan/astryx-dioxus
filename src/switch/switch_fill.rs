//! Reads the opposite themed fill without cloning or painting a second track.

use wasm_bindgen::JsValue;
use web_sys::{HtmlElement, HtmlInputElement};

const FILL_READ: &str = "data-astryx-switch-fill-read";

/// Restore every temporarily changed value before returning, including on a failed read.
pub(super) fn read_fill_of(
    input: &HtmlInputElement,
    track: &HtmlElement,
    is_on: bool,
) -> Result<String, JsValue> {
    let checked = input.checked();
    let preview = input.get_attribute("data-switch-preview");
    let fill_read = track.get_attribute(FILL_READ);
    let style = track.style();
    let background = style.get_property_value("background-color")?;
    let priority = style.get_property_priority("background-color");
    let transition = style.get_property_value("transition-property")?;
    let transition_priority = style.get_property_priority("transition-property");
    let read = (|| {
        // Keep both pseudo-elements alive: removing their presentation marker
        // during a style read would detach a running compositor fade.
        style.set_property("transition-property", "none")?;
        track.set_attribute(FILL_READ, if is_on { "true" } else { "false" })?;
        input.remove_attribute("data-switch-preview")?;
        input.set_checked(is_on);
        style.remove_property("background-color")?;
        let view = track
            .owner_document()
            .and_then(|document| document.default_view())
            .ok_or_else(|| JsValue::from_str("Switch fill requires its document window"))?;
        view.get_computed_style(track)?
            .ok_or_else(|| JsValue::from_str("Switch fill has no computed style"))?
            .get_property_value("background-color")
    })();
    input.set_checked(checked);
    let restore: Result<(), JsValue> = (|| {
        restore_attribute(input, "data-switch-preview", preview.as_deref())?;
        restore_attribute(track, FILL_READ, fill_read.as_deref())?;
        if background.is_empty() {
            style.remove_property("background-color")?;
        } else {
            style.set_property_with_priority("background-color", &background, &priority)?;
        }
        if transition.is_empty() {
            style.remove_property("transition-property")?;
        } else {
            style.set_property_with_priority(
                "transition-property",
                &transition,
                &transition_priority,
            )?;
        }
        Ok(())
    })();
    restore?;
    read
}

fn restore_attribute(
    element: &web_sys::Element,
    name: &str,
    value: Option<&str>,
) -> Result<(), JsValue> {
    match value {
        Some(value) => element.set_attribute(name, value),
        None => element.remove_attribute(name),
    }
}
