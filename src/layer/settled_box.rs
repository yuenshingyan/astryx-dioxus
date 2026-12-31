//! Adapted from Astryx `Layer/settledBox.ts`, pin
//! 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.

#[cfg(target_arch = "wasm32")]
pub(crate) use self::browser::{bounding_box, settled_box};

/// A viewport border box in unrounded CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LayerBox {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl LayerBox {
    pub(crate) fn right(self) -> f64 {
        self.left + self.width
    }

    pub(crate) fn bottom(self) -> f64 {
        self.top + self.height
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::prelude::wasm_bindgen;
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::js_sys::{Array, Function, Reflect, parse_float};
    use web_sys::{CssStyleDeclaration, Element, HtmlElement};

    use super::LayerBox;

    const TRANSFORM_PROPERTIES: [&str; 4] = ["transform", "translate", "scale", "rotate"];
    type Matrix2D = [f64; 6];
    const IDENTITY: Matrix2D = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    const LAYOUT_UNITS_PER_PX: f64 = 64.0;
    const GRID_TOLERANCE_PX: f64 = 1.0 / 2048.0;
    const SCALE_TOLERANCE_PX: f64 = 1.0 / 32.0;

    #[wasm_bindgen]
    extern "C" {
        type BoxElement;

        #[wasm_bindgen(method, structural, catch, js_name = getBoundingClientRect)]
        fn client_rect(this: &BoxElement) -> Result<NativeRect, JsValue>;

        type NativeRect;

        #[wasm_bindgen(method, structural, getter)]
        fn left(this: &NativeRect) -> f64;
        #[wasm_bindgen(method, structural, getter)]
        fn top(this: &NativeRect) -> f64;
        #[wasm_bindgen(method, structural, getter)]
        fn width(this: &NativeRect) -> f64;
        #[wasm_bindgen(method, structural, getter)]
        fn height(this: &NativeRect) -> f64;
    }

    /// Read an element's current transformed border box.
    pub(crate) fn bounding_box(element: &Element) -> Result<LayerBox, JsValue> {
        let rect = element.unchecked_ref::<BoxElement>().client_rect()?;
        Ok(LayerBox {
            left: rect.left(),
            top: rect.top(),
            width: rect.width(),
            height: rect.height(),
        })
    }

    fn is_set(value: &str) -> bool {
        !value.is_empty() && value != "none"
    }

    fn has_transform(style: &CssStyleDeclaration) -> Result<bool, JsValue> {
        for name in TRANSFORM_PROPERTIES {
            if is_set(&style.get_property_value(name)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn multiply(m: Matrix2D, n: Matrix2D) -> Matrix2D {
        [
            m[0] * n[0] + m[2] * n[1],
            m[1] * n[0] + m[3] * n[1],
            m[0] * n[2] + m[2] * n[3],
            m[1] * n[2] + m[3] * n[3],
            m[0] * n[4] + m[2] * n[5] + m[4],
            m[1] * n[4] + m[3] * n[5] + m[5],
        ]
    }

    fn transform_of(style: &CssStyleDeclaration) -> Result<Option<Matrix2D>, JsValue> {
        let translate = style.get_property_value("translate")?;
        let rotate = style.get_property_value("rotate")?;
        let scale = style.get_property_value("scale")?;
        let transform = style.get_property_value("transform")?;
        let mut matrix = IDENTITY;
        if is_set(&translate) {
            let parts: Vec<_> = translate.split_whitespace().collect();
            if parts.len() > 2 || parts.iter().any(|part| !part.ends_with("px")) {
                return Ok(None);
            }
            let x = parts.first().map_or(0.0, |v| parse_float(v));
            let y = parts.get(1).map_or(0.0, |v| parse_float(v));
            matrix = multiply(matrix, [1.0, 0.0, 0.0, 1.0, x, y]);
        }
        if is_set(&rotate) {
            let Some(degrees) = rotate.strip_suffix("deg") else {
                return Ok(None);
            };
            let Ok(degrees) = degrees.parse::<f64>() else {
                return Ok(None);
            };
            let (sin, cos) = degrees.to_radians().sin_cos();
            matrix = multiply(matrix, [cos, sin, -sin, cos, 0.0, 0.0]);
        }
        if is_set(&scale) {
            let parts: Vec<_> = scale.split_whitespace().collect();
            if parts.len() > 2 {
                return Ok(None);
            }
            let x = parts.first().map_or(1.0, |v| parse_float(v));
            let y = parts.get(1).map_or(x, |v| parse_float(v));
            matrix = multiply(matrix, [x, 0.0, 0.0, y, 0.0, 0.0]);
        }
        if is_set(&transform) {
            let Some(list) = transform
                .strip_prefix("matrix(")
                .and_then(|v| v.strip_suffix(')'))
            else {
                return Ok(None);
            };
            let values: Vec<_> = list.split(',').map(parse_float).collect();
            let Ok(values) = <Vec<f64> as TryInto<Matrix2D>>::try_into(values) else {
                return Ok(None);
            };
            matrix = multiply(matrix, values);
        }
        Ok(matrix
            .iter()
            .all(|value| value.is_finite())
            .then_some(matrix))
    }

    fn is_axis_aligned([a, b, c, d, _, _]: Matrix2D) -> bool {
        b == 0.0 && c == 0.0 && a != 0.0 && d != 0.0
    }

    fn can_undo_by_calculation(layer: &HtmlElement) -> Result<bool, JsValue> {
        let zoom = Reflect::get(layer.as_ref(), &"currentCSSZoom".into())?
            .as_f64()
            .unwrap_or(1.0);
        if zoom != 1.0 {
            return Ok(false);
        }
        let animations = Reflect::get(layer.as_ref(), &"getAnimations".into())?;
        if !animations.is_function() {
            return Ok(true);
        }
        let animations = animations
            .unchecked_into::<Function>()
            .call0(layer.as_ref())?;
        for animation in Array::from(&animations).iter() {
            if Reflect::get(&animation, &"pending".into())?.as_bool() == Some(true) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn layout_size(style: &CssStyleDeclaration) -> Result<(f64, f64), JsValue> {
        let px = |name: &str| -> Result<f64, JsValue> {
            let value = parse_float(&style.get_property_value(name)?);
            Ok(if value.is_nan() { 0.0 } else { value })
        };
        let is_content_box = style.get_property_value("box-sizing")? != "border-box";
        let extra = |sides: [&str; 2]| -> Result<f64, JsValue> {
            if !is_content_box {
                return Ok(0.0);
            }
            sides.iter().try_fold(0.0, |sum, side| {
                Ok(sum + px(&format!("padding-{side}"))? + px(&format!("border-{side}-width"))?)
            })
        };
        Ok((
            px("width")? + extra(["left", "right"])?,
            px("height")? + extra(["top", "bottom"])?,
        ))
    }

    fn carries_scale(
        rect: LayerBox,
        style: &CssStyleDeclaration,
        [a, _, _, d, _, _]: Matrix2D,
    ) -> Result<bool, JsValue> {
        let (width, height) = layout_size(style)?;
        if width <= 0.0 || height <= 0.0 {
            return Ok(false);
        }
        let scaled_error =
            (rect.width - width * a.abs()).abs() + (rect.height - height * d.abs()).abs();
        let unscaled_error = (rect.width - width).abs() + (rect.height - height).abs();
        Ok(scaled_error + SCALE_TOLERANCE_PX < unscaled_error)
    }

    fn on_layout_grid(value: f64) -> f64 {
        let snapped = (value * LAYOUT_UNITS_PER_PX).round() / LAYOUT_UNITS_PER_PX;
        if (snapped - value).abs() < GRID_TOLERANCE_PX {
            snapped
        } else {
            value
        }
    }

    fn untransform(
        rect: LayerBox,
        layer: &HtmlElement,
        style: &CssStyleDeclaration,
        matrix: Matrix2D,
    ) -> Result<LayerBox, JsValue> {
        let [a, b, c, d, e, f] = matrix;
        let is_exact = is_axis_aligned(matrix);
        let width = if is_exact {
            rect.width / a.abs()
        } else {
            f64::from(layer.offset_width())
        };
        let height = if is_exact {
            rect.height / d.abs()
        } else {
            f64::from(layer.offset_height())
        };
        if !is_exact && width <= 0.0 {
            return Ok(rect);
        }
        let origin = style.get_property_value("transform-origin")?;
        let mut origin = origin.split_whitespace().map(parse_float);
        let origin_x = origin.next().unwrap_or(0.0);
        let origin_y = origin.next().unwrap_or(0.0);
        let x = width / 2.0 - origin_x;
        let y = height / 2.0 - origin_y;
        let centre_x = a * x + c * y + e;
        let centre_y = b * x + d * y + f;
        let left = rect.left + rect.width / 2.0 - centre_x - origin_x;
        let top = rect.top + rect.height / 2.0 - centre_y - origin_y;
        if !is_exact {
            return Ok(LayerBox {
                left,
                top,
                width,
                height,
            });
        }
        let snapped_left = on_layout_grid(left);
        let snapped_top = on_layout_grid(top);
        Ok(LayerBox {
            left: snapped_left,
            top: snapped_top,
            width: on_layout_grid(left + width) - snapped_left,
            height: on_layout_grid(top + height) - snapped_top,
        })
    }

    /// Read the layer's chosen position without its entrance transform. Reads
    /// alone suffice for a carried axis-aligned scale and for transitioned
    /// transforms. Otherwise temporarily override all four transform properties
    /// in the same task, preserving inline values and priorities even on error.
    pub(crate) fn settled_box(layer: &HtmlElement) -> Result<LayerBox, JsValue> {
        let view = layer.owner_document().and_then(|doc| doc.default_view());
        let style = view
            .as_ref()
            .map(|view| view.get_computed_style(layer))
            .transpose()?
            .flatten();
        let Some(style) = style else {
            return bounding_box(layer);
        };
        if !has_transform(&style)? {
            return bounding_box(layer);
        }
        let matrix = transform_of(&style)?;
        if let Some(matrix) = matrix
            && is_axis_aligned(matrix)
            && can_undo_by_calculation(layer)?
        {
            let rect = bounding_box(layer)?;
            if carries_scale(rect, &style, matrix)? {
                return untransform(rect, layer, &style, matrix);
            }
        }
        let transitions = style.get_property_value("transition-property")?;
        let durations = style.get_property_value("transition-duration")?;
        let durations: Vec<_> = durations.split(',').map(parse_float).collect();
        let is_transitioned = transitions.split(',').enumerate().any(|(index, name)| {
            (name.trim() == "all" || TRANSFORM_PROPERTIES.contains(&name.trim()))
                && durations
                    .get(index % durations.len())
                    .copied()
                    .unwrap_or(0.0)
                    > 0.0
        });
        if is_transitioned {
            let rect = bounding_box(layer)?;
            return match matrix {
                Some(matrix) => untransform(rect, layer, &style, matrix),
                None => Ok(rect),
            };
        }
        let inline = layer.style();
        let saved = TRANSFORM_PROPERTIES
            .iter()
            .map(|name| {
                Ok((
                    *name,
                    inline.get_property_value(name)?,
                    inline.get_property_priority(name),
                ))
            })
            .collect::<Result<Vec<_>, JsValue>>()?;
        let measured = (|| {
            for name in TRANSFORM_PROPERTIES {
                inline.set_property_with_priority(name, "none", "important")?;
            }
            let rect = bounding_box(layer)?;
            let under = view
                .as_ref()
                .map(|view| view.get_computed_style(layer))
                .transpose()?
                .flatten();
            if let Some(under) = under
                && has_transform(&under)?
                && let Some(matrix) = transform_of(&under)?
            {
                return untransform(rect, layer, &under, matrix);
            }
            Ok(rect)
        })();
        let mut restore_error = None;
        // Attempt every restoration even if an individual CSS write fails.
        for (name, value, priority) in saved {
            let restored = if value.is_empty() {
                inline.remove_property(name).map(|_| ())
            } else {
                inline.set_property_with_priority(name, &value, &priority)
            };
            if let Err(err) = restored {
                restore_error.get_or_insert(err);
            }
        }
        let rect = measured?;
        if let Some(err) = restore_error {
            return Err(err);
        }
        Ok(rect)
    }
}
