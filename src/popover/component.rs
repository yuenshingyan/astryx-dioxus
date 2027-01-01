use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::use_popover::use_popover_runtime;
use crate::layer::{LayerDepthProvider, layer_inset_style};
use crate::layout::padding::spacing_step_css;
use crate::{InteractiveRole, InteractiveRoleProvider, LayerPlacement, SizeValue, SpacingStep};

/// Alignment along the edge shared by the anchor and the popover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverAlignment {
    /// Align logical starts.
    #[default]
    Start,
    /// Center on the anchor.
    Center,
    /// Align logical ends.
    End,
}

impl PopoverAlignment {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// Semantics of the anchored surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverRole {
    /// Expose the surface as a dialog.
    #[default]
    Dialog,
    /// Let the caller's content supply its own semantics.
    None,
}

/// Bindings for the button that anchors and opens the popover.
#[derive(Clone, PartialEq)]
pub struct PopoverTriggerRenderProps {
    /// Use as the button's `id`.
    pub anchor_id: String,
    /// Use as `aria-controls`.
    pub controls: String,
    /// Use as `aria-expanded`.
    pub is_expanded: bool,
    /// Toggle the requested state on activation.
    pub onclick: EventHandler<MouseEvent>,
}

/// A click-triggered interactive surface, anchored by default.
#[component]
pub fn Popover(
    /// Explicit trigger renderer. Ignored when using children or `anchor_ref`.
    #[props(default = Callback::new(|_: PopoverTriggerRenderProps| VNode::empty()))]
    trigger: Callback<PopoverTriggerRenderProps, Element>,
    content: Element,
    #[props(default)] label: String,
    #[props(default)] is_open: Option<bool>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    #[props(default = LayerPlacement::Below)] placement: LayerPlacement,
    #[props(default)] alignment: PopoverAlignment,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] padding: Option<SpacingStep>,
    #[props(default)] class: String,
    /// Styles the painted surface.
    #[props(default)]
    style: String,
    #[props(default)] role: PopoverRole,
    #[props(default = true)] is_modal: bool,
    #[props(default = true)] is_enabled: bool,
    #[props(default = true)] has_close_button: bool,
    #[props(default = true)] has_auto_focus: bool,
    #[props(default = true)] has_light_dismiss: bool,
    #[props(default = true)] has_escape_dismiss: bool,
    #[props(default = "Close popover".to_owned())] close_button_label: String,
    /// DOM ID of an external button (or element containing one), for sibling mode.
    anchor_ref: Option<String>,
    /// Automatically bind the first button or element with `role="button"`.
    children: Option<Element>,
) -> Element {
    let id = use_hook(|| format!("astryx-popover-{}", current_scope_id().0));
    let (is_expanded, request, onmounted) =
        use_popover_runtime(id.clone(), is_open, on_open_change, true);
    let anchor_id = format!("{id}-trigger");
    let (trigger, mode, anchor_id) = if let Some(external) = anchor_ref {
        (None, "external", external)
    } else if let Some(children) = children {
        (
            Some(rsx! {
                InteractiveRoleProvider { role: Some(InteractiveRole::Button),
                    div { id: anchor_id.clone(), class: "astryx-popover__anchor", {children} }
                }
            }),
            "children",
            anchor_id,
        )
    } else {
        (
            Some(trigger.call(PopoverTriggerRenderProps {
                anchor_id: anchor_id.clone(),
                controls: id.clone(),
                is_expanded,
                onclick: Callback::new(move |event: MouseEvent| {
                    if is_enabled && event.default_action_enabled() {
                        request.call(!is_expanded);
                    }
                }),
            })),
            "explicit",
            anchor_id,
        )
    };
    let padding = padding.map_or("var(--spacing-3)", spacing_step_css);
    let mut panel_style = format!("--_popover-padding:{padding};position-anchor:--{id};");
    let inset = layer_inset_style();
    if let Some(inset) = &inset {
        panel_style.push_str(inset);
    }
    let has_auto_width = width.is_none();
    if let Some(width) = width {
        let width = width.as_css()?;
        panel_style.push_str(&format!("--_popover-width:{width};"));
    }
    panel_style.push_str(&style);
    let has_dialog_role = role == PopoverRole::Dialog;
    let label = (!label.trim().is_empty()).then_some(label);
    rsx! {
        {trigger}
        div { id, class: format!("astryx-popover astryx-popover--component {class}"), style: panel_style,
            popover: "manual", role: has_dialog_role.then_some("dialog"),
            "aria-label": if has_dialog_role { label } else { None },
            "aria-modal": (has_dialog_role && is_modal && is_expanded).then_some("true"),
            "data-popover-anchor": anchor_id,
            "data-popover-trigger-mode": mode,
            "data-popover-enabled": is_enabled.to_string(),
            "data-popover-autofocus": has_auto_focus.to_string(),
            "data-popover-light-dismiss": has_light_dismiss.to_string(),
            "data-popover-escape-dismiss": has_escape_dismiss.to_string(),
            "data-layer-inset": inset.is_some().then_some("true"),
            "data-auto-width": has_auto_width.then_some("true"),
            "data-open": is_expanded.to_string(), "data-placement": placement.as_str(),
            "data-alignment": alignment.as_str(), onmounted, tabindex: has_dialog_role.then_some(-1),
            LayerDepthProvider { {content} }
            if has_close_button {
                button { class: "astryx-popover__close", r#type: "button", tabindex: 0,
                    onclick: move |_| request.call(false), "{close_button_label}" }
            }
        }
    }
}
