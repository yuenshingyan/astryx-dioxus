// Tooltip owns the retained surface content and theme; Layer owns geometry.
use wasm_bindgen::JsValue;
use web_sys::Element;

use super::native::copy_theme;
use crate::LayerPlacement;
use crate::layer::truncation_presentation::TruncationPresentation;

pub(super) struct TruncationTip {
    content: Element,
    layer: TruncationPresentation,
}

impl TruncationTip {
    pub(super) fn new(trigger: &Element, tip: &Element) -> Result<Self, JsValue> {
        let document = trigger
            .owner_document()
            .ok_or_else(|| JsValue::from_str("truncation requires an owner document"))?;
        let content = document.create_element("div")?;
        content.set_class_name("astryx-truncation-tooltip__content");
        tip.set_text_content(None);
        tip.append_child(&content)?;
        if let Some(dialog) = trigger.closest("dialog:modal")? {
            dialog.append_child(tip)?;
        }
        let layer = TruncationPresentation::new(trigger, tip, placement(trigger))?;
        Ok(Self { content, layer })
    }

    pub(super) fn update(&self, trigger: &Element, tip: &Element, text: &str) {
        if self.content.text_content().as_deref() != Some(text) {
            self.content.set_text_content(Some(text));
        }
        copy_theme(
            trigger,
            tip,
            &[
                "direction",
                "color-scheme",
                "--color-background-inverted",
                "--color-background-surface",
                "--radius-container",
                "--font-family-body",
                "--text-body-size",
                "--text-body-leading",
                "--text-body-weight",
                "--spacing-1",
                "--spacing-2",
                "--spacing-4",
                "--duration-fast-max",
                "--ease-standard",
                "--astryx-layer-inset-block-start",
                "--astryx-layer-inset-block-end",
                "--astryx-layer-inset-inline-start",
                "--astryx-layer-inset-inline-end",
            ],
        );
        let _ = self.layer.set_placement(placement(trigger));
    }

    pub(super) fn show(&mut self) -> bool {
        self.layer.show().unwrap_or(false)
    }

    pub(super) fn hide(&mut self) {
        let _ = self.layer.hide();
    }
}

fn placement(trigger: &Element) -> LayerPlacement {
    match trigger
        .get_attribute("data-astryx-truncation-placement")
        .as_deref()
    {
        Some("below") => LayerPlacement::Below,
        Some("start") => LayerPlacement::Start,
        Some("end") => LayerPlacement::End,
        _ => LayerPlacement::Above,
    }
}
