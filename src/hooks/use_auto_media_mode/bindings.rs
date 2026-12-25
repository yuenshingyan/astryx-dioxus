use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect, Uint8ClampedArray};
use web_sys::{Document, Element, Window};

use super::color::Rgba;

// Native DOM bindings for APIs not exposed by the project's web-sys features.
#[wasm_bindgen]
extern "C" {
    type CanvasElement;
    type CanvasContext;
    type PixelData;
    type CssApi;
    pub(super) type AttributeObserver;

    #[wasm_bindgen(method, structural, catch, js_name = getContext)]
    fn get_context(
        this: &CanvasElement,
        kind: &str,
        options: &Object,
    ) -> Result<Option<CanvasContext>, JsValue>;
    #[wasm_bindgen(method, structural, js_name = clearRect)]
    fn clear_rect(this: &CanvasContext, x: f64, y: f64, width: f64, height: f64);
    #[wasm_bindgen(method, structural, setter = "fillStyle")]
    fn set_fill_style(this: &CanvasContext, color: &str);
    #[wasm_bindgen(method, structural, js_name = fillRect)]
    fn fill_rect(this: &CanvasContext, x: f64, y: f64, width: f64, height: f64);
    #[wasm_bindgen(method, structural, catch, js_name = getImageData)]
    fn get_image_data(
        this: &CanvasContext,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Result<PixelData, JsValue>;
    #[wasm_bindgen(method, structural, getter)]
    fn data(this: &PixelData) -> Uint8ClampedArray;
    #[wasm_bindgen(method, structural, catch)]
    fn supports(this: &CssApi, property: &str, value: &str) -> Result<bool, JsValue>;

    #[wasm_bindgen(method, structural, catch)]
    pub(super) fn observe(
        this: &AttributeObserver,
        target: &Element,
        options: &Object,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    pub(super) fn disconnect(this: &AttributeObserver);
}

pub(super) struct ColorReader {
    css: CssApi,
    context: CanvasContext,
}

impl ColorReader {
    pub(super) fn new(document: &Document, window: &Window) -> Option<Self> {
        let css = Reflect::get(window.as_ref(), &"CSS".into()).ok()?;
        if css.is_null_or_undefined() {
            return None;
        }
        let canvas = document.create_element("canvas").ok()?;
        let context = canvas
            .unchecked_ref::<CanvasElement>()
            .get_context("2d", &enabled_option("willReadFrequently").ok()?)
            .ok()??;
        Some(Self {
            css: css.unchecked_into(),
            context,
        })
    }

    pub(super) fn parse(&self, color: &str) -> Option<Rgba> {
        if color.is_empty() || !self.css.supports("color", color).ok()? {
            return None;
        }
        self.context.clear_rect(0.0, 0.0, 1.0, 1.0);
        self.context.set_fill_style(color);
        self.context.fill_rect(0.0, 0.0, 1.0, 1.0);
        let data = self.context.get_image_data(0.0, 0.0, 1.0, 1.0).ok()?.data();
        let pixel = [0, 1, 2, 3].map(|channel| data.get_index(channel));
        Some(Rgba::from_pixel(pixel))
    }
}

pub(super) fn new_observer(
    window: &Window,
    schedule: &Function,
) -> Result<AttributeObserver, JsValue> {
    let constructor: Function =
        Reflect::get(window.as_ref(), &"MutationObserver".into())?.dyn_into()?;
    let args = Array::of1(schedule.as_ref());
    Ok(Reflect::construct(&constructor, &args)?.unchecked_into())
}

pub(super) fn enabled_option(name: &str) -> Result<Object, JsValue> {
    let options = Object::new();
    Reflect::set(options.as_ref(), &name.into(), &JsValue::TRUE)?;
    Ok(options)
}
