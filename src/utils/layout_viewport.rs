//! Layout-pixel viewport measurement from Astryx `utils/layoutViewport.ts`.
//! See `THIRD_PARTY_NOTICES.md`.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Reflect, WeakMap};
use web_sys::{Document, HtmlElement, Window};

thread_local! {
    static THICKNESSES: WeakMap<Document, JsValue> = WeakMap::new_typed();
}

pub(crate) fn layout_viewport_height(view: &Window) -> Result<f64, JsValue> {
    let height = number(view.as_ref(), "innerHeight")?;
    let width = number(view.as_ref(), "innerWidth")?;
    let viewport = property(view.as_ref(), "visualViewport");
    let visual_width = number(&viewport, "width").unwrap_or(0.0);
    let scale = number(&viewport, "scale").unwrap_or(1.0);
    let height = if visual_width > 0.0
        && (width - visual_width).abs() < (width - visual_width * scale).abs()
    {
        height * scale
    } else {
        height
    };
    Ok(height - horizontal_scrollbar_height(view)?)
}

fn horizontal_scrollbar_height(view: &Window) -> Result<f64, JsValue> {
    let Some(document) = view.document() else {
        return Ok(0.0);
    };
    let Some(root) = document.document_element() else {
        return Ok(0.0);
    };
    let gap = number(view.as_ref(), "innerHeight")? - f64::from(root.client_height());
    if gap <= 0.0 || root.scroll_width() <= root.client_width() {
        return Ok(0.0);
    }
    let ratio = number(view.as_ref(), "devicePixelRatio").unwrap_or(1.0);
    let known = THICKNESSES.with(|cache| cache.get_checked(&document));
    if let Some(known) = known {
        let known: Array = known.unchecked_into();
        if known.get(0).as_f64() == Some(ratio)
            && let Some(thickness) = known.get(1).as_f64()
        {
            return Ok(gap.min(thickness));
        }
    }
    let probe: HtmlElement = document.create_element("div")?.dyn_into()?;
    probe.set_attribute(
        "style",
        "position:absolute;top:-200px;width:100px;height:100px;overflow:scroll;visibility:hidden",
    )?;
    let parent = document
        .body()
        .map(Into::into)
        .or_else(|| document.document_element());
    let Some(parent) = parent else { return Ok(0.0) };
    parent.append_child(&probe)?;
    let thickness = f64::from(probe.offset_height() - probe.client_height());
    probe.remove();
    let record = Array::new();
    record.push(&ratio.into());
    record.push(&thickness.into());
    THICKNESSES.with(|cache| cache.set(&document, record.as_ref()));
    Ok(gap.min(thickness))
}

pub(crate) fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(crate) fn number(value: &JsValue, name: &str) -> Result<f64, JsValue> {
    Reflect::get(value, &name.into())?
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| {
            JsValue::from_str(&format!("Browser property {name} is not a finite number"))
        })
}

pub(crate) fn call(value: &JsValue, name: &str) -> Result<JsValue, JsValue> {
    let function: Function = Reflect::get(value, &name.into())?.dyn_into()?;
    function.call0(value)
}
