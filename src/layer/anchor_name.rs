// Adapted from Astryx Layer/anchorName.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
use wasm_bindgen::JsValue;
use web_sys::CssStyleDeclaration;

pub(crate) const ANCHOR_NAME: &str = "anchor-name";

pub(crate) fn anchor_names(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty() && *name != "none")
}

fn change_anchor_name(
    style: &CssStyleDeclaration,
    name: &str,
    should_add: bool,
) -> Result<(), JsValue> {
    let previous = style.get_property_value(ANCHOR_NAME)?;
    let mut names: Vec<_> = anchor_names(&previous).collect();
    if names.contains(&name) == should_add {
        return Ok(());
    }
    if should_add {
        names.push(name);
    } else {
        names.retain(|existing| *existing != name);
    }
    style.set_property_with_priority(
        ANCHOR_NAME,
        &names.join(", "),
        &style.get_property_priority(ANCHOR_NAME),
    )
}

pub(crate) fn add_anchor_name(style: &CssStyleDeclaration, name: &str) -> Result<(), JsValue> {
    change_anchor_name(style, name, true)
}

pub(crate) fn remove_anchor_name(style: &CssStyleDeclaration, name: &str) -> Result<(), JsValue> {
    change_anchor_name(style, name, false)
}
