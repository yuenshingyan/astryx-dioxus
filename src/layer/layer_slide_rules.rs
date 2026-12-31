//! Adapted from Astryx `Layer/layerSlideRules.ts` and the position-area/fallback
//! helpers in `Layer/useLayer.tsx`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

#[cfg(target_arch = "wasm32")]
pub(crate) use self::browser::ensure_slide_rules;
use super::use_layer::{LayerAlignment, LayerPlacement};

pub(crate) const LAYER_CLEARANCE_PROPERTY: &str = "--_astryx-layer-clearance";

/// Resolve both axes against the layer's own writing direction, including
/// when a subtree's RTL layer is portaled into the document's top layer.
pub(crate) const fn position_area(
    placement: LayerPlacement,
    alignment: LayerAlignment,
) -> &'static str {
    match (placement, alignment) {
        (LayerPlacement::Above, LayerAlignment::Start) => "self-block-start span-self-inline-end",
        (LayerPlacement::Above, LayerAlignment::Center) => "self-block-start",
        (LayerPlacement::Above, LayerAlignment::End) => "self-block-start span-self-inline-start",
        (LayerPlacement::Below, LayerAlignment::Start) => "self-block-end span-self-inline-end",
        (LayerPlacement::Below, LayerAlignment::Center) => "self-block-end",
        (LayerPlacement::Below, LayerAlignment::End) => "self-block-end span-self-inline-start",
        (LayerPlacement::Start, LayerAlignment::Start) => "self-inline-start span-self-block-end",
        (LayerPlacement::Start, LayerAlignment::Center) => "self-inline-start",
        (LayerPlacement::Start, LayerAlignment::End) => "self-inline-start span-self-block-start",
        (LayerPlacement::End, LayerAlignment::Start) => "self-inline-end span-self-block-end",
        (LayerPlacement::End, LayerAlignment::Center) => "self-inline-end",
        (LayerPlacement::End, LayerAlignment::End) => "self-inline-end span-self-block-start",
    }
}

#[derive(Clone, Copy)]
enum SlideSide {
    Same,
    Opposite,
}

fn slide_rule_name(
    placement: LayerPlacement,
    alignment: LayerAlignment,
    side: SlideSide,
) -> String {
    let side = match side {
        SlideSide::Same => "same",
        SlideSide::Opposite => "opposite",
    };
    format!(
        "--astryx-layer-slide-{}-{}-{side}",
        placement.as_str(),
        alignment.as_str()
    )
}

/// Try mirrored margins before named full-axis slides. Centred placements
/// retain the source's one-sided spans before the full-span slide options.
pub(crate) fn position_try_fallbacks(
    placement: LayerPlacement,
    alignment: LayerAlignment,
) -> String {
    let flips = "flip-block, flip-inline, flip-block flip-inline";
    let slides = format!(
        "{}, {}",
        slide_rule_name(placement, alignment, SlideSide::Same),
        slide_rule_name(placement, alignment, SlideSide::Opposite)
    );
    if alignment != LayerAlignment::Center {
        return format!("{flips}, {slides}");
    }
    let (same, opposite, first, second) = match placement {
        LayerPlacement::Above => ("top", "bottom", "left", "right"),
        LayerPlacement::Below => ("bottom", "top", "left", "right"),
        LayerPlacement::Start => ("left", "right", "top", "bottom"),
        LayerPlacement::End => ("right", "left", "top", "bottom"),
    };
    format!(
        "{flips}, {same} span-{first}, {same} span-{second}, {opposite} span-{first}, {opposite} span-{second}, {slides}"
    )
}

/// Overflow away from, never back over, an anchor that must remain clear.
pub(crate) const fn anchor_clear_alignment(side: LayerPlacement) -> &'static str {
    match side {
        LayerPlacement::Above | LayerPlacement::Start => "unsafe self-end",
        LayerPlacement::Below | LayerPlacement::End => "unsafe self-start",
    }
}

/// One combined list, not an extension of the standard fallbacks: browsers
/// may try no more than five options. Own-size positions precede room-sized
/// fits, and a fit remains eligible only on the roomier block side.
pub(crate) const fn anchor_clear_fallbacks(placement: LayerPlacement) -> &'static str {
    match placement {
        LayerPlacement::Above => {
            "flip-block, --astryx-layer-beside-end, --astryx-layer-beside-start, --astryx-layer-fit-above, --astryx-layer-fit-below"
        }
        LayerPlacement::Below => {
            "flip-block, --astryx-layer-beside-end, --astryx-layer-beside-start, --astryx-layer-fit-below, --astryx-layer-fit-above"
        }
        LayerPlacement::Start | LayerPlacement::End => "",
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::JsValue;
    use web_sys::Document;

    use super::{LAYER_CLEARANCE_PROPERTY, SlideSide, slide_rule_name};
    use crate::layer::layer_viewport_inset::{
        GUTTER_BLOCK, GUTTER_BLOCK_FALLBACK, GUTTER_INLINE, GUTTER_INLINE_FALLBACK,
    };
    use crate::layer::use_layer::{LayerAlignment, LayerPlacement};

    const SLIDE_RULES_ID: &str = "astryx-layer-slide-rules";

    fn pair(property: &str, fallback: &str, value: &str) -> String {
        format!("{property}:{fallback};{property}:{value};")
    }

    fn block_gutter(property: &str) -> String {
        pair(property, GUTTER_BLOCK_FALLBACK, GUTTER_BLOCK)
    }

    fn inline_gutter(property: &str) -> String {
        pair(property, GUTTER_INLINE_FALLBACK, GUTTER_INLINE)
    }

    fn opposite(placement: LayerPlacement) -> LayerPlacement {
        match placement {
            LayerPlacement::Above => LayerPlacement::Below,
            LayerPlacement::Below => LayerPlacement::Above,
            LayerPlacement::Start => LayerPlacement::End,
            LayerPlacement::End => LayerPlacement::Start,
        }
    }

    fn area_for(placement: LayerPlacement) -> &'static str {
        match placement {
            LayerPlacement::Above => "self-block-start span-all",
            LayerPlacement::Below => "self-block-end span-all",
            LayerPlacement::Start => "self-inline-start span-all",
            LayerPlacement::End => "self-inline-end span-all",
        }
    }

    fn placement_margins(placement: LayerPlacement) -> String {
        let clearance = format!("var({LAYER_CLEARANCE_PROPERTY}, 0px)");
        match placement {
            LayerPlacement::Above => format!(
                "margin-block-end:{clearance};{}",
                block_gutter("margin-block-start")
            ),
            LayerPlacement::Below => format!(
                "margin-block-start:{clearance};{}",
                block_gutter("margin-block-end")
            ),
            LayerPlacement::Start => format!(
                "margin-inline-end:{clearance};{}",
                inline_gutter("margin-inline-start")
            ),
            LayerPlacement::End => format!(
                "margin-inline-start:{clearance};{}",
                inline_gutter("margin-inline-end")
            ),
        }
    }

    fn alignment_margins(placement: LayerPlacement) -> String {
        match placement {
            LayerPlacement::Above | LayerPlacement::Below => format!(
                "{}{}inset-inline-start:0;inset-inline-end:0;",
                inline_gutter("margin-inline-start"),
                inline_gutter("margin-inline-end")
            ),
            LayerPlacement::Start | LayerPlacement::End => format!(
                "{}{}inset-block-start:0;inset-block-end:0;",
                block_gutter("margin-block-start"),
                block_gutter("margin-block-end")
            ),
        }
    }

    fn slide_rules_css() -> String {
        let mut css = String::new();
        for placement in [
            LayerPlacement::Above,
            LayerPlacement::Below,
            LayerPlacement::Start,
            LayerPlacement::End,
        ] {
            for alignment in [
                LayerAlignment::Start,
                LayerAlignment::Center,
                LayerAlignment::End,
            ] {
                for side in [SlideSide::Same, SlideSide::Opposite] {
                    let landing = match side {
                        SlideSide::Same => placement,
                        SlideSide::Opposite => opposite(placement),
                    };
                    css.push_str(&format!(
                        "@position-try {}{{position-area:{};{}{}}}",
                        slide_rule_name(placement, alignment, side),
                        area_for(landing),
                        placement_margins(landing),
                        alignment_margins(landing)
                    ));
                }
            }
        }
        // These four static options share the same sheet and source gutter
        // values as the generated placement/alignment combinations above.
        css.push_str(include_str!(
            "../../assets/styles/layer/layer-slide-rules.css"
        ));
        css
    }

    /// Install once in this document's head before the first opening paints.
    /// Never insert it next to or inside a role-bearing layer.
    pub(crate) fn ensure_slide_rules(document: &Document) -> Result<(), JsValue> {
        if document.get_element_by_id(SLIDE_RULES_ID).is_some() {
            return Ok(());
        }
        let head = document.query_selector("head")?.ok_or_else(|| {
            JsValue::from_str("Cannot install layer slide rules: the document has no head")
        })?;
        let style = document.create_element("style")?;
        style.set_id(SLIDE_RULES_ID);
        style.set_text_content(Some(&slide_rules_css()));
        head.append_child(&style)?;
        Ok(())
    }
}
