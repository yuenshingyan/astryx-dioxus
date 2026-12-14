use std::future::Future;
use std::pin::Pin;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::hooks::use_announce::ANNOUNCE_CONTROLLER;
use crate::hooks::use_press_feedback::PRESS_FEEDBACK_CONTROLLER;
use crate::i18n::use_message;
use crate::tooltip::use_tooltip::{TOOLTIP_CONTROLLER, tooltip_element};
use crate::utils::hit_area::HIT_AREA_CONTROLLER;
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::utils::touch_hit_area::TOUCH_HIT_AREA_CONTROLLER;
use crate::{
    FieldLabel, FieldStatus, FieldStatusInput, FieldStatusVariant, IndicatorSize, InputStatusType,
    SizeValue, Spinner, SpinnerSize,
};

/// Logical position of a switch's label.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SwitchLabelPosition {
    Start,
    #[default]
    End,
}

/// Spacing between the label and control.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SwitchLabelSpacing {
    #[default]
    Hug,
    Spread,
}

/// Caller-owned async work for the requested switch value.
pub type SwitchChangeAction = Callback<bool, Pin<Box<dyn Future<Output = ()>>>>;

/// A controlled native on/off switch.
#[component]
pub fn Switch(
    label: String,
    value: bool,
    #[props(default)] on_change: Option<EventHandler<bool>>,
    #[props(default)] id: Option<String>,
    #[props(default)] html_name: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] is_disabled: bool,
    /// Keep the current value and block activation while a caller-owned operation runs.
    #[props(default)]
    is_loading: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] size: IndicatorSize,
    #[props(default)] label_position: SwitchLabelPosition,
    #[props(default)] label_spacing: SwitchLabelSpacing,
    #[props(default)] width: Option<SizeValue>,
    /// Run after `on_change`; display the requested value until the future completes.
    #[props(default)]
    change_action: Option<SwitchChangeAction>,
    /// Artwork shown alongside the label.
    #[props(default)]
    label_icon: Option<Element>,
    /// Explain why a disabled switch cannot be changed.
    #[props(default)]
    disabled_message: Option<String>,
    /// Access the native checkbox (including its focus methods).
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Called when the native checkbox receives focus.
    #[props(default)]
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Called when the native checkbox loses focus.
    #[props(default)]
    onblur: Option<EventHandler<FocusEvent>>,
) -> Element {
    let owner = use_hook(|| format!("astryx-switch-{}", current_scope_id().0));
    let id = id.unwrap_or_else(|| owner.clone());
    let label_input_id = id.clone();
    let mut optimistic = use_signal(|| None::<bool>);
    let displayed = optimistic().unwrap_or(value);
    let is_busy = is_loading || optimistic().is_some();
    let is_optional = is_optional && !is_required;
    let disabled_message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let disabled_message_id = disabled_message
        .as_ref()
        .map(|_| format!("{owner}-tooltip"));
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let is_error = status
        .as_ref()
        .is_some_and(|status| status.status_type == InputStatusType::Error);
    let status = status.and_then(|status| {
        Some((
            status.status_type,
            status.message.filter(|text| !text.is_empty())?,
            status.message_id.unwrap_or_else(|| format!("{id}-status")),
        ))
    });
    let descriptions = [
        description_id.as_deref(),
        status.as_ref().map(|(_, _, id)| id.as_str()),
        disabled_message_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let loading_message = use_message("@astryx.switch.loading", "Loading");
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let size = if size == IndicatorSize::Small {
        "sm"
    } else {
        "md"
    };
    let position = if label_position == SwitchLabelPosition::Start {
        "start"
    } else {
        "end"
    };
    rsx! {
        div { class: "astryx-switch-field", style: width.and_then(|width| width.as_css().ok()).map(|width| format!("width:{width}")),
            div { class: "astryx-switch-field__row", "data-position": position,
                "data-spread": (label_spacing == SwitchLabelSpacing::Spread && !is_label_hidden).then_some("true"),
                "data-label-hidden": is_label_hidden.then_some("true"),
                "data-astryx-rendered-tooltip": disabled_message.is_some().then_some("true"),
                span { class: "astryx-switch-control", "data-size": size,
                    input { id: id.clone(), r#type: "checkbox", role: "switch", checked: displayed,
                        name: if is_disabled { None } else { html_name },
                        form: is_disabled.then(String::new), required: is_required,
                        "aria-disabled": is_disabled.then_some("true"), "aria-required": is_required.then_some("true"),
                        "aria-invalid": (is_error || is_required).then(|| is_error.to_string()),
                        "aria-busy": is_busy.then_some("true"),
                        "data-astryx-switch-loading-message": is_busy.then_some(loading_message),
                        "data-astryx-switch-disabled-message": disabled_message.clone(),
                        "aria-describedby": (!descriptions.is_empty()).then_some(descriptions),
                        "data-astryx-switch-owner": owner.clone(), "data-checked": displayed.to_string(),
                        onfocus: move |event| { if let Some(handler) = onfocus { handler.call(event); } },
                        onblur: move |event| { if let Some(handler) = onblur { handler.call(event); } },
                        onmounted: {
                            let owner = owner.clone();
                            move |event| {
                                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                                let eval = document::eval(&format!("{INPUT_STREAM_CONTROLLER}\n{}\n{}\n{}\n{}\n{}\n{}",
                                    ANNOUNCE_CONTROLLER, HIT_AREA_CONTROLLER, TOUCH_HIT_AREA_CONTROLLER,
                                    TOOLTIP_CONTROLLER, PRESS_FEEDBACK_CONTROLLER, include_str!("sync_switch.js"),
                                ));
                                let _ = eval.send(owner.clone());
                                controller.set(Some(eval));
                                if let Some(handler) = onmounted { handler.call(event); }
                            }
                        },
                        onclick: move |event| {
                            if is_disabled || is_loading || optimistic.peek().is_some() { event.prevent_default(); }
                        },
                        onchange: move |event| {
                            if is_disabled || is_loading || optimistic.peek().is_some() { return; }
                            let next = event.checked();
                            if let Some(handler) = on_change { handler.call(next); }
                            if let Some(action) = change_action && event.default_action_enabled() {
                                optimistic.set(Some(next));
                                spawn(async move {
                                    action.call(next).await;
                                    optimistic.set(None);
                                });
                            }
                        },
                    }
                    span { class: "astryx-switch", "aria-hidden": "true",
                        span { class: "astryx-switch-thumb",
                            if is_busy { Spinner { size: SpinnerSize::Small, is_decorative: true } }
                        }
                    }
                    label { class: "astryx-switch-hit-area", r#for: id, "aria-hidden": "true" }
                }
                FieldLabel { class: "astryx-switch-label", label, input_id: label_input_id, label_icon, label_tooltip,
                    is_label_hidden, is_disabled, is_optional, is_required,
                    description: description.map(|text| rsx! { "{text}" }), description_id,
                }
            }
            {tooltip_element(&owner, disabled_message.as_deref())}
            if let Some((severity, message, id)) = status {
                FieldStatus { r#type: severity, message, id, variant: FieldStatusVariant::DETACHED }
            }
        }
    }
}
