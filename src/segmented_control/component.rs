use dioxus::core::current_scope_id;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use super::browser::use_segmented_mount;
use super::segmented_control_context::{SegmentedControlContext, Settings};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{ElementSize, use_size};

/// Inline sizing of the segment track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedControlLayout {
    /// Fit the segments to their content.
    #[default]
    Hug,
    /// Divide the available width among the segments.
    Fill,
}

/// A named radio group whose selected value is owned by the caller.
#[component]
pub fn SegmentedControl(
    label: String,
    value: String,
    on_change: EventHandler<String>,
    children: Element,
    #[props(default)] layout: SegmentedControlLayout,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] is_disabled: bool,
    /// Explains why the whole group is unavailable, on hover and keyboard focus.
    #[props(default)]
    disabled_message: Option<String>,
) -> Element {
    let id = use_hook(|| format!("astryx-segmented-control-{}", current_scope_id().0));
    let size = use_size(size);
    let message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let reason_id = message.as_ref().map(|_| format!("{id}-tooltip"));
    let tooltip_mounted = use_feedback_controller(
        PressFeedbackConfig {
            id: id.clone(),
            label: label.clone(),
            tooltip: message.clone(),
            is_icon_only: false,
            is_loading: false,
            is_disabled: true,
        },
        false,
        message.is_some(),
    );
    let tooltip = tooltip_element(&id, message.as_deref());
    let settings = Settings {
        value,
        on_change,
        is_disabled,
        reason_id: reason_id.clone(),
    };
    let SegmentedControlContext(mut context) =
        use_context_provider(|| SegmentedControlContext(Signal::new(settings.clone())));
    if *context.peek() != settings {
        context.set(settings);
    }
    #[cfg(target_arch = "wasm32")]
    let segmented_mounted = use_segmented_mount();
    rsx! {
        div { id: id.clone(), class: "astryx-segmented-control", role: "radiogroup", "aria-label": label,
            "aria-disabled": is_disabled.then_some("true"), "aria-describedby": reason_id,
            "data-astryx-feedback-id": id, "data-size": size.as_str(),
            "data-fill": (layout == SegmentedControlLayout::Fill).then_some("true"),
            onmounted: move |event| {
                #[cfg(target_arch = "wasm32")]
                segmented_mounted.call(event.clone());
                tooltip_mounted.call(event);
            },
            {children}
        }
        {tooltip}
    }
}
