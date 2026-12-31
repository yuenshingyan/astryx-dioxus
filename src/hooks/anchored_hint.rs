//! Shared surface from Astryx hooks/anchoredHint.tsx.

use dioxus::prelude::*;

use crate::{
    ContextLayer, ContextLayerRenderProps, LayerAlignment, LayerPlacement, LayerPositioning,
};

pub(crate) fn render_anchored_hint(
    layer: &ContextLayer,
    content: Element,
    is_interactive: bool,
) -> Element {
    let class = if is_interactive {
        "astryx-anchored-hint"
    } else {
        "astryx-anchored-hint astryx-anchored-hint--passive"
    };
    layer.render(
        content,
        ContextLayerRenderProps {
            positioning: LayerPositioning::Anchor {
                placement: LayerPlacement::Below,
                alignment: LayerAlignment::Start,
                offset: None,
            },
            class: class.to_owned(),
            style: "margin:0;margin-block-start:var(--spacing-2);".to_owned(),
            ..Default::default()
        },
    )
}
