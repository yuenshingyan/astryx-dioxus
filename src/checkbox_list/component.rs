use std::future::Future;
use std::pin::Pin;

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::checkbox_list_context::{CheckboxListSettings, use_checkbox_list_context};
use crate::form_layout::form_layout_context::{FormLayoutContext, FormLayoutDirection};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::input_group::input_group_internal_context::InputGroupInternalContext;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{
    Field, FieldStatusInput, FieldStatusPlacement, InputStatusType, List, ListDensity, SizeValue,
};

/// Async work for a proposed collection selection.
pub type CheckboxListChangeAction = Callback<Vec<String>, Pin<Box<dyn Future<Output = ()>>>>;

/// A named checkbox group with standalone rows or a controlled collection.
#[component]
pub fn CheckboxList(
    label: String,
    /// List rows containing checkbox controls.
    children: Element,
    /// Selected item identities. Even an empty vector enables collection mode.
    #[props(default)]
    value: Option<Vec<String>>,
    /// Receives the full proposed selection in collection mode.
    #[props(default)]
    on_change: Option<EventHandler<Vec<String>>>,
    /// Shows the proposed selection and marks the toggled item busy while work is pending.
    #[props(default)]
    change_action: Option<CheckboxListChangeAction>,
    #[props(default)] description: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_optional: bool,
    /// Require at least one checked option. Ignored when `is_optional` is set.
    #[props(default)]
    is_required: bool,
    /// Make every option unavailable without removing it from the tab order.
    #[props(default)]
    is_disabled: bool,
    /// Explain why the whole group is unavailable, on hover and keyboard focus.
    #[props(default)]
    disabled_message: Option<String>,
    /// Prevent changes without dimming the options.
    #[props(default)]
    is_read_only: bool,
    #[props(default)] density: ListDensity,
    #[props(default)] has_dividers: bool,
    #[props(default)] width: Option<SizeValue>,
    /// Legacy field class. Prefer `container_class`.
    #[props(default)]
    class: String,
    /// Legacy field style. Prefer `container_style`.
    #[props(default)]
    style: String,
    /// Class on the field container, except in InputGroup or horizontal-label layouts.
    #[props(default)]
    container_class: String,
    /// Inline declarations on the same element as `container_class`.
    #[props(default)]
    container_style: String,
    /// Class on the visual group control, never on a native input.
    #[props(default)]
    control_class: String,
    /// Inline declarations on the visual group control.
    #[props(default)]
    control_style: String,
    /// Native attributes for the group, not its enclosing field.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| format!("astryx-checkbox-list-{}", current_scope_id().0));
    let message = disabled_message.filter(|message| is_disabled && !message.trim().is_empty());
    let disabled_reason_id = message.as_ref().map(|_| format!("{id}-tooltip"));
    let tooltip = tooltip_element(&id, message.as_deref());
    let tooltip_mounted = use_feedback_controller(
        PressFeedbackConfig {
            id: id.clone(),
            label: label.clone(),
            tooltip: message,
            is_icon_only: false,
            is_loading: false,
            is_disabled: true,
        },
        false,
        disabled_reason_id.is_some(),
    );
    use_checkbox_list_context(CheckboxListSettings {
        value,
        on_change,
        change_action,
        density,
        is_disabled,
        disabled_reason_id: disabled_reason_id.clone(),
        is_read_only,
        is_invalid: status
            .as_ref()
            .is_some_and(|status| status.status_type == InputStatusType::Error),
    });
    let is_required = is_required && !is_optional;
    let validation_mounted =
        use_required_group(id.clone(), is_required && !is_disabled && !is_read_only);
    let has_container_slot = try_consume_context::<InputGroupInternalContext>().is_none()
        && !try_consume_context::<FormLayoutContext>()
            .is_some_and(|context| context().direction == FormLayoutDirection::HorizontalLabels);
    let (class, style) = if has_container_slot {
        (
            format!("{class} {container_class}"),
            if style.is_empty() || container_style.is_empty() {
                style + &container_style
            } else {
                format!("{style};{container_style}")
            },
        )
    } else {
        (class, style)
    };
    let group_id = id.clone();
    let label_id = format!("{id}-label");
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let status = status.map(|mut status| {
        if status
            .message
            .as_ref()
            .is_some_and(|message| !message.is_empty())
        {
            // A message has one ID; whitespace would split its ARIA reference.
            status.message_id = Some(
                status
                    .message_id
                    .filter(|id| !id.is_empty() && !id.contains(char::is_whitespace))
                    .unwrap_or_else(|| format!("{id}-status")),
            );
        } else {
            status.message_id = None;
        }
        status
    });
    let labelled_by = join_ids([
        Some(label_id.as_str()),
        attribute_text(&attributes, "aria-labelledby"),
    ]);
    let described_by = join_ids([
        attribute_text(&attributes, "aria-describedby"),
        description_id.as_deref(),
        status
            .as_ref()
            .and_then(|status| status.message_id.as_deref()),
        disabled_reason_id.as_deref(),
    ]);
    let aria_disabled = if is_disabled {
        Some("true".to_owned())
    } else {
        attributes.iter().find_map(|attr| match &attr.value {
            AttributeValue::Text(value) if attr.name == "aria-disabled" => Some(value.clone()),
            AttributeValue::Bool(value) if attr.name == "aria-disabled" => Some(value.to_string()),
            _ => None,
        })
    };
    let attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "class"
                    | "style"
                    | "role"
                    | "aria-labelledby"
                    | "aria-describedby"
                    | "data-astryx-checkbox-list"
                    | "data-astryx-feedback-id"
                    | "data-astryx-rendered-tooltip"
                    | "aria-disabled"
            )
        })
        .collect::<Vec<_>>();
    rsx! {
        Field { label, input_id: id, label_id, is_group_label: true, is_label_hidden, is_optional, is_required,
            is_disabled, description, description_id, status, status_variant: FieldStatusPlacement::Detached,
            width, class: format!("astryx-checkbox-list {class}"), style,
            div { class: "astryx-checkbox-list__group {control_class}", style: (!control_style.is_empty()).then_some(control_style),
                role: "group", "aria-labelledby": labelled_by, "aria-describedby": described_by,
                "aria-disabled": aria_disabled, "data-astryx-checkbox-list": group_id.clone(),
                "data-astryx-feedback-id": group_id, "data-astryx-rendered-tooltip": disabled_reason_id.is_some().then_some(""),
                onmounted: move |event: MountedEvent| {
                    validation_mounted.call(event.clone());
                    tooltip_mounted.call(event);
                },
                ..attributes,
                List { density, has_dividers, {children} }
            }
            {tooltip}
        }
    }
}

fn use_required_group(id: String, needs_validation: bool) -> EventHandler<MountedEvent> {
    let mut is_mounted = use_signal(|| false);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    use_effect(use_reactive(&needs_validation, move |needs_validation| {
        let previous = *controller.peek();
        if is_mounted() && needs_validation {
            if previous.is_none() {
                let eval = document::eval(concat!(
                    include_str!("../utils/shared_mutation_observer.js"),
                    "\n",
                    include_str!("required_group.js"),
                ));
                let _ = eval.send(&id);
                controller.set(Some(eval));
            }
        } else if let Some(eval) = previous {
            let _ = eval.send(());
            controller.set(None);
        }
    }));
    use_callback(move |_| is_mounted.set(true))
}

fn attribute_text<'a>(attributes: &'a [Attribute], name: &str) -> Option<&'a str> {
    attributes.iter().find_map(|attr| match &attr.value {
        AttributeValue::Text(text) if attr.name == name => Some(text.as_str()),
        _ => None,
    })
}

fn join_ids<'a>(ids: impl IntoIterator<Item = Option<&'a str>>) -> Option<String> {
    let ids = ids
        .into_iter()
        .flatten()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ");
    (!ids.is_empty()).then_some(ids)
}
