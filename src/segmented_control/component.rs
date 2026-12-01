use dioxus::core::current_scope_id;
use dioxus::prelude::*;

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
    let mount_id = id.clone();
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
    let mut controllers = use_signal(Vec::<document::Eval>::new);
    use_drop(move || {
        for eval in controllers.peek().iter() {
            let _ = eval.send(());
        }
    });
    rsx! {
        div { id: id.clone(), class: "astryx-segmented-control", role: "radiogroup", "aria-label": label,
            "aria-disabled": is_disabled.then_some("true"), "aria-describedby": reason_id,
            "data-astryx-feedback-id": id, "data-size": size.as_str(),
            "data-fill": (layout == SegmentedControlLayout::Fill).then_some("true"),
            onmounted: move |event| {
                for eval in controllers.peek().iter() {
                    let _ = eval.send(());
                }
                controllers.set([include_str!("segmented_control.js"), include_str!("use_segmented_selection_motion.js")]
                    .into_iter()
                    .map(|source| {
                        let eval = document::eval(source);
                        let _ = eval.send(mount_id.clone());
                        eval
                    })
                    .collect());
                tooltip_mounted.call(event);
            },
            {children}
        }
        {tooltip}
    }
}
