//! The animation tempo is scoped to the element's theme.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::CssStyleDeclaration;
use web_sys::js_sys::{Function, Reflect, global};

const TEMPO_PROPERTY: &str = "--_astryx-motion-tempo";

pub(crate) fn theme_tempo(style: Option<&CssStyleDeclaration>) -> f64 {
    style
        .and_then(|style| style.get_property_value(TEMPO_PROPERTY).ok())
        .and_then(|value| {
            let constructor = Reflect::get(&global(), &JsValue::from_str("Number"))
                .ok()?
                .dyn_into::<Function>()
                .ok()?;
            constructor
                .call1(&JsValue::UNDEFINED, &JsValue::from_str(&value))
                .ok()?
                .as_f64()
        })
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(1.0)
}
