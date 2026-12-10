use dioxus::prelude::*;

use astryx_dioxus::{
    Card, ResizableOptions, ResizeDirection, ResizeHandle, ResizeHandlePosition,
    ResizeHandleWithOptions, ResizePercentLimit, ResizePillPlacement, ResizeSize, SizeValue, Stack,
    StackDirection, Text, percent, pixel, use_resizable,
};

#[component]
pub(super) fn ResizeHandleExamples() -> Element {
    let preview = use_resizable(ResizableOptions {
        default_size: pixel(180.0),
        min_size: pixel(100.0),
        max_size: Some(pixel(280.0)),
        collapsible: true,
        ..ResizableOptions::default()
    });
    let invoice = use_resizable(ResizableOptions {
        default_size: pixel(320.0),
        min_size: pixel(240.0),
        max_size: Some(pixel(480.0)),
        ..ResizableOptions::default()
    });
    let mut height = use_signal(|| 100_u32);
    let floor = percent(40.0, Some(ResizePercentLimit::Floor(333.0)));
    let ceiling = percent(10.0, Some(ResizePercentLimit::Ceiling(400.0)));
    let preview_size = preview.size();
    let invoice_size = invoice.size();
    rsx! {
        section { id: "resize-handle-examples",
            h2 { "ResizeHandle" }
            p { "Drag the splitter or use the arrow keys to resize. Press Enter or double-click to collapse or restore the preview." }
            div { style: "display:flex",
                div { id: "resize-preview-pane", style: "flex:none;inline-size:{preview_size}px", Card { "Preview" } }
                ResizeHandleWithOptions { label: "Preview width", controls: "resize-preview-pane", resizable: preview, has_divider: true }
            }
            div { style: "display:flex;flex-direction:column;max-inline-size:280px",
                div { id: "resize-vertical-pane", style: "block-size:{height}px", "Details" }
                ResizeHandle { label: "Details height", controls: "resize-vertical-pane", value: height(), min: 50, max: 200,
                    direction: ResizeDirection::Vertical, is_reversed: true, on_resize: move |value| height.set(value) }
            }
            SizeExample { name: "Structured fixed pixels", basis_id: "resize-fixed-basis", default_size: pixel(333.0) }
            SizeExample { name: "One-time structured default", basis_id: "resize-default-basis", default_size: floor }
            h3 { "Any element, sized by the hook" }
            Stack { direction: StackDirection::Horizontal,
                Card { id: "resize-invoice-preview", width: SizeValue::from(format!("{invoice_size}px")), style: "flex-shrink:0",
                    Text { "Invoice INV-2041, $1,280.00, due Nov 18" }
                }
                ResizeHandleWithOptions { resizable: invoice, controls: "resize-invoice-preview", label: "Resize invoice preview" }
                Text { "Line items, payments and notes for the selected invoice." }
            }
            SizeExample { name: "Live percentage floor", basis_id: "resize-floor-basis", default_size: pixel(0.0), min_size: floor }
            SizeExample { name: "Live percentage ceiling", basis_id: "resize-ceiling-basis", default_size: pixel(500.0), max_size: ceiling }
            h3 { "Handle option matrix" }
            for is_vertical in [false, true] {
                for variant in HandleCase::ALL {
                    HandleOptionExample { is_vertical, variant }
                }
            }
        }
    }
}

#[component]
fn SizeExample(
    name: &'static str,
    basis_id: &'static str,
    default_size: ResizeSize,
    #[props(default = pixel(50.0))] min_size: ResizeSize,
    #[props(default)] max_size: Option<ResizeSize>,
) -> Element {
    let region = use_resizable(ResizableOptions {
        default_size,
        min_size,
        max_size,
        basis_id: Some(basis_id.into()),
        ..ResizableOptions::default()
    });
    let pane_id = format!("{basis_id}-pane");
    let size = region.size();
    rsx! {
        h3 { "{name}" }
        p { "Resize the outer box to change the percentage basis." }
        div { id: basis_id, style: "display:flex;resize:horizontal;overflow:auto;min-inline-size:200px;max-inline-size:100%;inline-size:520px;min-block-size:48px",
            div { id: pane_id.clone(), style: "flex:none;inline-size:{size}px;background:var(--color-background-muted);overflow:hidden", "{size:.1} px" }
            ResizeHandleWithOptions { resizable: region, controls: pane_id.clone(), label: name, has_divider: true }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum HandleCase {
    Default,
    Start,
    End,
    Center,
    Reversed,
    Disabled,
    Divider,
    Overlay,
    AutoHide,
}

impl HandleCase {
    const ALL: [Self; 9] = [
        Self::Default,
        Self::Start,
        Self::End,
        Self::Center,
        Self::Reversed,
        Self::Disabled,
        Self::Divider,
        Self::Overlay,
        Self::AutoHide,
    ];
}

// Each case owns a region so keyboard and collapse checks cannot affect its neighbors.
#[component]
fn HandleOptionExample(is_vertical: bool, variant: HandleCase) -> Element {
    let direction = if is_vertical {
        ResizeDirection::Vertical
    } else {
        ResizeDirection::Horizontal
    };
    let region = use_resizable(ResizableOptions {
        direction,
        default_size: pixel(100.0),
        min_size: pixel(50.0),
        max_size: Some(pixel(180.0)),
        collapsible: true,
        ..ResizableOptions::default()
    });
    let axis = if is_vertical {
        "vertical"
    } else {
        "horizontal"
    };
    let index = HandleCase::ALL
        .iter()
        .position(|case| *case == variant)
        .unwrap_or(0);
    let id = format!("resize-option-{axis}-{index}");
    let pane_id = format!("{id}-pane");
    let is_overlay = variant == HandleCase::Overlay;
    let pill_placement = match variant {
        HandleCase::Start => ResizePillPlacement::Start,
        HandleCase::End => ResizePillPlacement::End,
        HandleCase::Center => ResizePillPlacement::Center,
        _ => ResizePillPlacement::Auto,
    };
    let size = region.size();
    let frame_style = if is_vertical {
        "display:flex;flex-direction:column;position:relative;overflow:clip;width:200px;height:200px"
    } else {
        "display:flex;position:relative;overflow:clip;width:200px;height:100px"
    };
    let pane_style = if is_vertical {
        format!("flex:none;height:{size}px")
    } else {
        format!("flex:none;width:{size}px")
    };
    rsx! {
        div { id: id.clone(), style: frame_style,
            div { id: pane_id.clone(), style: pane_style, "{axis} case {index}" }
            ResizeHandleWithOptions {
                resizable: region, controls: pane_id.clone(), label: id.clone(),
                direction,
                position: if is_overlay { ResizeHandlePosition::Overlay } else { ResizeHandlePosition::Inline },
                pill_placement,
                is_reversed: variant == HandleCase::Reversed,
                is_disabled: variant == HandleCase::Disabled,
                has_divider: variant == HandleCase::Divider || is_overlay,
                is_always_visible: variant != HandleCase::AutoHide,
            }
        }
    }
}
