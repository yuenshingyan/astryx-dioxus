//! Adapted from Astryx `Layer/layerEntranceSide.ts`, pin
//! 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.

#[cfg(target_arch = "wasm32")]
pub(crate) use self::browser::{read_layer_entrance_side, write_layer_entrance_side};
use super::settled_box::LayerBox;

/// A physical-axis step toward the anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntranceStep {
    Negative,
    Zero,
    Positive,
}

impl EntranceStep {
    #[cfg(target_arch = "wasm32")]
    fn as_str(self) -> &'static str {
        match self {
            Self::Negative => "-1",
            Self::Zero => "0",
            Self::Positive => "1",
        }
    }
}

/// The settled side and meeting point used by a layer's entrance animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LayerEntranceSide {
    pub(crate) x: EntranceStep,
    pub(crate) y: EntranceStep,
    pub(crate) origin_x: f64,
    pub(crate) origin_y: f64,
    /// `None` for a point anchor; otherwise the nonnegative room to its edge.
    pub(crate) gap: Option<f64>,
}

/// Determine the dominant axis between the two centres. A layer covering the
/// anchor's centre scales about that centre without a step; a sized anchor
/// caps the step at its edge, while a point anchor takes the whole step.
pub(crate) fn layer_entrance_side(layer: LayerBox, anchor: LayerBox) -> Option<LayerEntranceSide> {
    if layer.width <= 0.0 || layer.height <= 0.0 {
        return None;
    }
    let anchor_x = anchor.left + anchor.width / 2.0;
    let anchor_y = anchor.top + anchor.height / 2.0;
    let origin_x = (anchor_x - layer.left).clamp(0.0, layer.width);
    let origin_y = (anchor_y - layer.top).clamp(0.0, layer.height);
    let is_point = anchor.width <= 1.0 && anchor.height <= 1.0;
    let is_covering_anchor =
        origin_x > 0.0 && origin_x < layer.width && origin_y > 0.0 && origin_y < layer.height;
    if is_covering_anchor {
        return Some(LayerEntranceSide {
            x: EntranceStep::Zero,
            y: EntranceStep::Zero,
            origin_x,
            origin_y,
            gap: Some(0.0),
        });
    }
    let apart_x =
        (layer.left + layer.width / 2.0 - anchor_x) / ((layer.width + anchor.width) / 2.0);
    let apart_y =
        (layer.top + layer.height / 2.0 - anchor_y) / ((layer.height + anchor.height) / 2.0);
    if apart_y.abs() >= apart_x.abs() {
        let is_below = apart_y > 0.0;
        return Some(LayerEntranceSide {
            x: EntranceStep::Zero,
            y: if is_below {
                EntranceStep::Negative
            } else {
                EntranceStep::Positive
            },
            origin_x,
            origin_y: if is_below { 0.0 } else { layer.height },
            gap: (!is_point).then(|| {
                (if is_below {
                    layer.top - anchor.bottom()
                } else {
                    anchor.top - layer.bottom()
                })
                .max(0.0)
            }),
        });
    }
    let is_right = apart_x > 0.0;
    Some(LayerEntranceSide {
        x: if is_right {
            EntranceStep::Negative
        } else {
            EntranceStep::Positive
        },
        y: EntranceStep::Zero,
        origin_x: if is_right { 0.0 } else { layer.width },
        origin_y,
        gap: (!is_point).then(|| {
            (if is_right {
                layer.left - anchor.right()
            } else {
                anchor.left - layer.right()
            })
            .max(0.0)
        }),
    })
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::JsValue;
    use web_sys::{Element, HtmlElement};

    use super::{LayerEntranceSide, layer_entrance_side};
    use crate::layer::settled_box::{bounding_box, settled_box};

    const LAYER_ENTER_X_PROPERTY: &str = "--_astryx-layer-enter-x";
    const LAYER_ENTER_Y_PROPERTY: &str = "--_astryx-layer-enter-y";
    const LAYER_ENTER_ORIGIN_PROPERTY: &str = "--_astryx-layer-enter-origin";
    const LAYER_ENTER_GAP_PROPERTY: &str = "--_astryx-layer-enter-gap";

    /// Measure the anchor first: no subsequent read may follow the temporary
    /// transform writes/restoration that `settled_box` can perform.
    pub(crate) fn read_layer_entrance_side(
        layer: &HtmlElement,
        anchor: &Element,
    ) -> Result<Option<LayerEntranceSide>, JsValue> {
        let anchor_box = bounding_box(anchor)?;
        Ok(layer_entrance_side(settled_box(layer)?, anchor_box))
    }

    fn px(value: f64) -> String {
        // JavaScript Math.round rounds negative ties toward positive infinity.
        let rounded = (value * 1000.0 + 0.5).floor() / 1000.0;
        format!("{}px", if rounded == 0.0 { 0.0 } else { rounded })
    }

    /// Write only, after the measurement pass. `None` resets each property to
    /// `initial`, preventing nested layers from inheriting the parent's side.
    pub(crate) fn write_layer_entrance_side(
        layer: &HtmlElement,
        side: Option<LayerEntranceSide>,
    ) -> Result<(), JsValue> {
        let style = layer.style();
        style.set_property(
            LAYER_ENTER_X_PROPERTY,
            side.map_or("initial", |side| side.x.as_str()),
        )?;
        style.set_property(
            LAYER_ENTER_Y_PROPERTY,
            side.map_or("initial", |side| side.y.as_str()),
        )?;
        let origin = side.map_or_else(
            || "initial".to_owned(),
            |side| format!("{} {}", px(side.origin_x), px(side.origin_y)),
        );
        style.set_property(LAYER_ENTER_ORIGIN_PROPERTY, &origin)?;
        // Floor rather than round: an entrance must never cross the anchor's edge.
        let gap = side.and_then(|side| side.gap).map_or_else(
            || "initial".to_owned(),
            |gap| format!("{}px", (gap * 1000.0).floor() / 1000.0),
        );
        style.set_property(LAYER_ENTER_GAP_PROPERTY, &gap)
    }
}
