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
    CheckboxIndicator, CheckboxIndicatorState, FieldLabel, FieldStatus, FieldStatusInput,
    FieldStatusVariant, Icon, IndicatorSize, InputStatusType, SizeValue, Spinner, SpinnerShade,
    SpinnerSize,
};

/// Async work for a requested checkbox value and its native change event.
pub type CheckboxInputChangeAction = Callback<(bool, FormEvent), Pin<Box<dyn Future<Output = ()>>>>;

/// Artwork preceding the checkbox label.
#[derive(Clone, PartialEq)]
pub enum CheckboxInputLabelIcon {
    /// Built-in semantic icon name or registered extension key.
    Name(String),
    /// Custom noninteractive content.
    Content(Element),
}

/// Controlled native checkbox with a decorative indicator and field label.
#[component]
pub fn CheckboxInput(
    label: String,
    value: CheckboxIndicatorState,
    /// Reports the requested boolean, without the native event.
    #[props(default)]
    on_change: Option<EventHandler<bool>>,
    /// Reports the requested boolean and the native change event. Prevent its
    /// default action to skip `change_action`.
    #[props(default)]
    on_change_event: Option<EventHandler<(bool, FormEvent)>>,
    /// Runs after change callbacks. Shows the requested value while the future
    /// is pending, then returns control to `value`.
    #[props(default)]
    change_action: Option<CheckboxInputChangeAction>,
    #[props(default)] id: Option<String>,
    #[props(default)] html_name: Option<String>,
    #[props(default)] description: Option<String>,
    /// ID references for additional descriptions owned by the caller.
    #[props(default)]
    described_by: Option<String>,
    /// ID references for a visible label owned by a composite control.
    #[props(default)]
    labelled_by: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_read_only: bool,
    /// Block activation and show progress during a caller-owned operation.
    #[props(default)]
    is_loading: bool,
    #[props(default)] is_required: bool,
    /// Mark the field optional unless it is explicitly required.
    #[props(default)]
    is_optional: bool,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] size: IndicatorSize,
    /// Set the width of the whole field, including its label and status.
    #[props(default)]
    width: Option<SizeValue>,
    /// Artwork preceding the label.
    #[props(default)]
    label_icon: Option<CheckboxInputLabelIcon>,
    /// Explanation shown on hover and focus when disabled.
    #[props(default)]
    disabled_message: Option<String>,
    /// Access the mounted native input, including its focus methods.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Called when the native input receives focus.
    #[props(default)]
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Called when the native input loses focus.
    #[props(default)]
    onblur: Option<EventHandler<FocusEvent>>,
) -> Element {
    let owner = use_hook(|| format!("astryx-checkbox-input-{}", current_scope_id().0));
    let id = id.unwrap_or_else(|| owner.clone());
    let label_input_id = id.clone();
    let mut pending = use_signal(|| None::<CheckboxIndicatorState>);
    let displayed = pending().unwrap_or(value);
    let is_busy = is_loading || pending().is_some();
    let is_checked = displayed == CheckboxIndicatorState::Checked;
    let is_mixed = displayed == CheckboxIndicatorState::Indeterminate;
    let has_hit_area = !is_label_hidden && !is_disabled && !is_read_only;
    let disabled_message =
        disabled_message.filter(|message| is_disabled && !message.trim().is_empty());
    let disabled_message_id = disabled_message
        .as_ref()
        .map(|_| format!("{owner}-tooltip"));
    let loading_message = use_message("@astryx.spinner.loading", "Loading");
    let label_icon = label_icon.map(|icon| match icon {
        CheckboxInputLabelIcon::Name(name) => rsx! { Icon { icon: name } },
        CheckboxInputLabelIcon::Content(content) => content,
    });
    let is_error = status
        .as_ref()
        .is_some_and(|status| status.status_type == InputStatusType::Error);
    let description = description.filter(|message| !message.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let status = status.and_then(|status| {
        Some((
            status.status_type,
            status.message.filter(|message| !message.is_empty())?,
            status.message_id.unwrap_or_else(|| format!("{id}-status")),
        ))
    });
    let described_by = [
        described_by.as_deref(),
        description_id.as_deref(),
        status.as_ref().map(|(_, _, id)| id.as_str()),
        disabled_message_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .flat_map(str::split_whitespace)
    .collect::<Vec<_>>()
    .join(" ");
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        div { class: "astryx-checkbox-input", style: width.and_then(|width| width.as_css().ok()).map(|width| format!("width:{width}")),
            div { class: "astryx-checkbox-input__row", "data-label-hidden": is_label_hidden.then_some("true"),
                "data-hit-area": has_hit_area.then_some(""),
                // The whole enabled row drives indicator hover, even while busy.
                "data-astryx-indicator-scope": (!is_disabled).then_some(""),
                span { class: "astryx-checkbox-input__control", "data-size": if size == IndicatorSize::Small { "sm" } else { "md" },
                    input { r#type: "checkbox", id: id.clone(), name: (!is_disabled).then_some(html_name).flatten(),
                        form: is_disabled.then_some(String::new()), required: is_required, checked: is_checked, readonly: is_read_only,
                        "data-astryx-checkbox-owner": owner.clone(), "data-checked": is_checked.to_string(), "data-mixed": is_mixed.to_string(),
                        "data-astryx-checkbox-disabled-message": disabled_message.clone(),
                        "data-astryx-checkbox-loading-message": is_busy.then_some(loading_message),
                        "aria-checked": is_mixed.then_some("mixed"), "aria-disabled": is_disabled.then_some("true"),
                        "aria-readonly": is_read_only.then_some("true"), "aria-busy": is_busy.then_some("true"),
                        "aria-required": is_required.then_some("true"),
                        "aria-invalid": (is_error || is_required).then(|| is_error.to_string()),
                        "aria-describedby": (!described_by.is_empty()).then_some(described_by), "aria-labelledby": labelled_by,
                        onmounted: {
                            let owner = owner.clone();
                            move |event| {
                                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                                let eval = document::eval(&format!("{INPUT_STREAM_CONTROLLER}\n{}\n{}\n{}\n{}\n{}\n{}",
                                    ANNOUNCE_CONTROLLER, HIT_AREA_CONTROLLER, TOUCH_HIT_AREA_CONTROLLER,
                                    TOOLTIP_CONTROLLER, PRESS_FEEDBACK_CONTROLLER, include_str!("sync_checkbox.js"),
                                ));
                                let _ = eval.send(owner.clone());
                                controller.set(Some(eval));
                                if let Some(handler) = onmounted { handler.call(event); }
                            }
                        },
                        onfocus: move |event| { if let Some(handler) = onfocus { handler.call(event); } },
                        onblur: move |event| { if let Some(handler) = onblur { handler.call(event); } },
                        onclick: move |event| {
                            if is_disabled || is_read_only || is_loading || pending.peek().is_some() { event.prevent_default(); }
                        },
                        onchange: move |event| {
                            if is_disabled || is_read_only || is_loading || pending.peek().is_some() { return; }
                            let checked = event.checked();
                            if let Some(handler) = on_change { handler.call(checked); }
                            if let Some(handler) = on_change_event { handler.call((checked, event.clone())); }
                            if let Some(action) = change_action && event.default_action_enabled() {
                                pending.set(Some(if checked { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked }));
                                // The form event reads the live input; hand it off before the DOM can restore the controlled value.
                                let future = action.call((checked, event));
                                spawn(async move {
                                    future.await;
                                    pending.set(None);
                                });
                            }
                        },
                    }
                    CheckboxIndicator { state: displayed, size, is_disabled,
                        replacement: is_busy.then(|| rsx! { Spinner { size: SpinnerSize::Small, shade: SpinnerShade::Inherit, is_decorative: true } }),
                    }
                }
                FieldLabel { label, input_id: label_input_id, is_label_hidden, is_disabled, is_required,
                    is_optional: is_optional && !is_required, label_icon,
                    description: description.map(|message| rsx! { "{message}" }), description_id,
                }
            }
            {tooltip_element(&owner, disabled_message.as_deref())}
            if let Some((severity, message, id)) = status {
                FieldStatus { r#type: severity, message, id, variant: FieldStatusVariant::DETACHED }
            }
        }
    }
}
