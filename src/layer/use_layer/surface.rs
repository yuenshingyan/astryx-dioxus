//! Retained marker/slot rendering for the public layer hook.

use dioxus::prelude::*;

use super::{
    Binding, Config, ContextLayerRenderProps, FixedLayerRenderProps, LayerAlignment,
    LayerPlacement, LayerPositioning, LayerTag, Mode, offset_css,
};
use crate::layer::layer_click_boundary::layer_click_boundary;
use crate::layer::layer_scoped_context::LayerContentBoundary;
use crate::layer::layer_slide_rules::{
    LAYER_CLEARANCE_PROPERTY, anchor_clear_alignment, anchor_clear_fallbacks, position_area,
    position_try_fallbacks,
};
use crate::layer::layer_viewport_inset::{
    GUTTER_BLOCK, GUTTER_BLOCK_FALLBACK, GUTTER_INLINE, GUTTER_INLINE_FALLBACK, MAX_BLOCK_SIZE,
    MAX_BLOCK_SIZE_FALLBACK, MAX_INLINE_SIZE, MAX_INLINE_SIZE_FALLBACK,
};

#[derive(Clone, PartialEq)]
pub(super) enum RenderOptions {
    Context(ContextLayerRenderProps),
    Fixed(FixedLayerRenderProps),
}

impl RenderOptions {
    pub(super) fn is_anchored(&self) -> bool {
        matches!(
            self,
            Self::Context(ContextLayerRenderProps {
                positioning: LayerPositioning::Anchor { .. },
                ..
            })
        )
    }
}

#[component]
pub(super) fn SurfaceSlot(
    binding: Binding,
    inset: Option<String>,
    config: Config,
    options: RenderOptions,
    children: Element,
) -> Element {
    let is_resolved = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    let mut is_resolved = is_resolved;
    let is_requested = *binding.0.is_requested.read();
    let is_fixed = matches!(options, RenderOptions::Fixed(_));
    let should_mount = is_fixed
        || (is_resolved()
            && (!matches!(config.mode, Mode::Context { is_lazy: true }) || is_requested));
    #[cfg(target_arch = "wasm32")]
    {
        let marker_binding = binding.clone();
        let cleanup = binding.clone();
        let marker_token = use_hook(|| cleanup.0.controller.next_marker());
        use_drop(move || cleanup.0.controller.remove_marker(marker_token));
        let marker_binding = marker_binding.clone();
        return rsx! {
            if !is_fixed {
                template {
                    onmounted: move |event| {
                        let result = marker_binding.0.controller.mount_marker(marker_token, event);
                        if result.is_ok() { is_resolved.set(true); }
                        marker_binding.record(&result);
                    },
                }
            }
            if should_mount {
                LayerSurface { binding, inset, config, options, children }
            }
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // No context surface or rich content enters unsafe server markup.
        // The client resolves the template's real parent before mounting it.
        rsx! {
            if !is_fixed { template {} }
            if should_mount { LayerSurface { binding, inset, config, options, children } }
        }
    }
}

#[component]
fn LayerSurface(
    binding: Binding,
    inset: Option<String>,
    config: Config,
    options: RenderOptions,
    children: Element,
) -> Element {
    #[cfg(target_arch = "wasm32")]
    let token = use_hook(|| {
        let next = binding.0.next_surface.get().saturating_add(1);
        binding.0.next_surface.set(next);
        next
    });
    let has_content = use_signal(|| matches!(options, RenderOptions::Fixed(_)));
    #[cfg(target_arch = "wasm32")]
    let mut has_content = has_content;
    #[cfg(target_arch = "wasm32")]
    {
        let cleanup = binding.clone();
        use_drop(move || cleanup.0.controller.remove_surface(token));
        let committed = binding.clone();
        let current_options = options.clone();
        let mut effect = use_effect(move || {
            if has_content() {
                let result = committed
                    .0
                    .controller
                    .content_committed(token, current_options.clone());
                committed.record(&result);
            }
        });
        effect.mark_dirty();
    }
    let is_anchored = options.is_anchored();
    let (tag, role, label, class, style, on_enter, on_leave) = match &options {
        RenderOptions::Context(props) => {
            let mut style = format!("position-anchor:{};", binding.0.anchor_id);
            if let LayerPositioning::Anchor {
                placement,
                alignment,
                offset,
            } = &props.positioning
            {
                let clear = if config.keeps_anchor_clear {
                    anchor_clear_fallbacks(*placement)
                } else {
                    ""
                };
                let fallbacks = if clear.is_empty() {
                    position_try_fallbacks(*placement, *alignment)
                } else {
                    clear.to_owned()
                };
                style.push_str(&format!(
                    "position-area:{};position-try-fallbacks:{fallbacks};",
                    position_area(*placement, *alignment)
                ));
                if !clear.is_empty() {
                    style.push_str(&format!(
                        "align-self:{};",
                        anchor_clear_alignment(*placement)
                    ));
                }
                let clearance = offset
                    .as_ref()
                    .map(offset_css)
                    .transpose()?
                    .unwrap_or_else(|| "0px".to_owned());
                style.push_str(&format!("{LAYER_CLEARANCE_PROPERTY}:{clearance};max-inline-size:{MAX_INLINE_SIZE_FALLBACK};max-inline-size:{MAX_INLINE_SIZE};max-block-size:{MAX_BLOCK_SIZE_FALLBACK};max-block-size:{MAX_BLOCK_SIZE};"));
                let (near, far) = match placement {
                    LayerPlacement::Above => ("margin-block-end", "margin-block-start"),
                    LayerPlacement::Below => ("margin-block-start", "margin-block-end"),
                    LayerPlacement::Start => ("margin-inline-end", "margin-inline-start"),
                    LayerPlacement::End => ("margin-inline-start", "margin-inline-end"),
                };
                let is_block = matches!(placement, LayerPlacement::Above | LayerPlacement::Below);
                let (gutter, fallback) = if is_block {
                    (GUTTER_BLOCK, GUTTER_BLOCK_FALLBACK)
                } else {
                    (GUTTER_INLINE, GUTTER_INLINE_FALLBACK)
                };
                style.push_str(&format!(
                    "{near}:{clearance};{far}:{fallback};{far}:{gutter};"
                ));
                let (start, end, gutter, fallback) = if is_block {
                    (
                        "margin-inline-start",
                        "margin-inline-end",
                        GUTTER_INLINE,
                        GUTTER_INLINE_FALLBACK,
                    )
                } else {
                    (
                        "margin-block-start",
                        "margin-block-end",
                        GUTTER_BLOCK,
                        GUTTER_BLOCK_FALLBACK,
                    )
                };
                if *alignment != LayerAlignment::Start {
                    style.push_str(&format!("{start}:{fallback};{start}:{gutter};"));
                }
                if *alignment != LayerAlignment::End {
                    style.push_str(&format!("{end}:{fallback};{end}:{gutter};"));
                }
            }
            if let Some(inset) = &inset {
                style.push_str(&inset.replace("--_astryx-layer-inset-", "--astryx-layer-inset-"));
            }
            style.push_str(&props.style);
            (
                props.tag,
                props.role.clone(),
                props.label.clone(),
                props.class.clone(),
                style,
                props.on_mouse_enter,
                props.on_mouse_leave,
            )
        }
        RenderOptions::Fixed(props) => (
            LayerTag::Div,
            None,
            None,
            props.class.clone(),
            format!("left:{}px;top:{}px;{}", props.x, props.y, props.style),
            None,
            None,
        ),
    };
    let (placement, alignment) = match &options {
        RenderOptions::Context(ContextLayerRenderProps {
            positioning:
                LayerPositioning::Anchor {
                    placement,
                    alignment,
                    ..
                },
            ..
        }) => (Some(placement.as_str()), Some(alignment.as_str())),
        _ => (None, None),
    };
    let kind = if is_anchored { "anchor" } else { "custom" };
    let clear_class = if config.keeps_anchor_clear {
        "astryx-layer--anchor-clear"
    } else {
        ""
    };
    let class = format!(
        "astryx-layer astryx-layer--{kind} {clear_class} astryx-layer-text-reset astryx-layer-structure-reset {class}"
    );
    let boundary = layer_click_boundary(&[]);
    #[cfg(target_arch = "wasm32")]
    let mounted_binding = binding.clone();
    let mounted = move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            let result = mounted_binding.0.controller.mount_surface(token, event);
            if result.is_ok() {
                has_content.set(true);
            }
            mounted_binding.record(&result);
        }
        #[cfg(not(target_arch = "wasm32"))]
        drop(event);
    };
    let on_enter = move |event: MouseEvent| {
        if let Some(callback) = on_enter {
            callback.call(event);
        }
    };
    let on_leave = move |event: MouseEvent| {
        if let Some(callback) = on_leave {
            callback.call(event);
        }
    };
    let popover = if config.light_dismiss {
        "auto"
    } else {
        "manual"
    };
    // Unsafe hosts receive only an empty retained container. Its native mounted
    // binding moves it to the resolved safe host before rich children mount.
    let content = if has_content() {
        rsx! { LayerContentBoundary { {children} } }
    } else {
        VNode::empty()
    };
    match tag {
        LayerTag::Div => rsx! {
            div { id: "{binding.0.id}", class, style, popover, role, "aria-label": label,
                "data-layer-anchored": is_anchored.then_some(""),
                "data-placement": placement, "data-alignment": alignment,
                onmouseenter: on_enter, onmouseleave: on_leave,
                onmounted: mounted, ..boundary, {content}
            }
        },
        LayerTag::Span => rsx! {
            span { id: "{binding.0.id}", class, style, popover, role, "aria-label": label,
                "data-layer-anchored": is_anchored.then_some(""),
                "data-placement": placement, "data-alignment": alignment,
                onmouseenter: on_enter, onmouseleave: on_leave,
                onmounted: mounted, ..boundary, {content}
            }
        },
    }
}
