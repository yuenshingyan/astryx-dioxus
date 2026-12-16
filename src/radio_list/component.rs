use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::radio_list_context::{RadioListContext, RadioListSettings};
use super::radio_list_reason_context::RadioListReasonContext;
use crate::form_layout::form_layout_context::{
    FormLayoutContext, FormLayoutDirection, FormOptionality,
};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::input_group::input_group_internal_context::InputGroupInternalContext;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{
    Field, FieldStatusInput, FieldStatusPlacement, IndicatorSize, InputStatusType, SizeValue,
};

/// Arrangement of the radio controls within the group.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum RadioListOrientation {
    /// Stack controls in a column.
    #[default]
    Vertical,
    /// Arrange controls along the inline axis.
    Horizontal,
}

/// Named field for a single controlled choice. Supply `value` and `on_change`
/// together with `RadioListItem` children whose values are distinct. Use a value
/// that matches no option for an empty selection. Caller-owned native radios are
/// also supported; their selection, disabled state, and name are caller-owned.
#[component]
pub fn RadioList(
    /// Visible name for the radio group.
    label: String,
    /// Radio controls sharing a caller-owned value and native name.
    children: Element,
    /// Selected value for RadioListItem descendants.
    #[props(default)]
    value: Option<String>,
    /// Receives selection requests from RadioListItem descendants.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
    /// Native form name shared by RadioListItem descendants. Omit for an internal name.
    #[props(default)]
    html_name: Option<String>,
    /// Disables RadioListItem descendants and overrides caller `aria-disabled` on the group.
    #[props(default)]
    is_disabled: bool,
    /// Explains why the group is disabled and keeps otherwise enabled options focusable.
    #[props(default)]
    disabled_message: Option<String>,
    #[props(default = IndicatorSize::Medium)] size: IndicatorSize,
    #[props(default)] description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] orientation: RadioListOrientation,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_optional: bool,
    /// Marks the group and its RadioListItem controls required, unless `is_optional`.
    #[props(default)]
    is_required: bool,
    #[props(default)] width: Option<SizeValue>,
    /// Class on the outer field.
    #[props(default)]
    class: String,
    /// Inline declarations on the outer field.
    #[props(default)]
    style: String,
    /// Class on the Field container, except in InputGroup or horizontal-label layouts.
    #[props(default)]
    container_class: String,
    /// Inline declarations on the same Field container as `container_class`.
    #[props(default)]
    container_style: String,
    /// Class on the radiogroup, not on its native inputs.
    #[props(default)]
    control_class: String,
    /// Inline declarations on the radiogroup, not on its native inputs.
    #[props(default)]
    control_style: String,
    /// Native attributes on the radio group.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| format!("astryx-radio-list-{}", current_scope_id().0));
    let message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let reason_id = message.as_ref().map(|_| format!("{id}-tooltip"));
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
        reason_id.is_some(),
    );
    let mut reason =
        use_context_provider(|| RadioListReasonContext(Signal::new(reason_id.clone())));
    if *reason.0.peek() != reason_id {
        reason.0.set(reason_id.clone());
    }
    let is_invalid = status
        .as_ref()
        .is_some_and(|status| status.status_type == InputStatusType::Error);
    // Resolve conflicting flags once so the visible marker, group ARIA and native
    // validation cannot disagree (including when a layout defaults to optional).
    let is_required = is_required && !is_optional;
    let settings = RadioListSettings {
        name: html_name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| id.clone()),
        value,
        on_change,
        size,
        is_disabled,
        is_required,
        is_invalid,
    };
    let mut context =
        use_context_provider(|| RadioListContext(Signal::new(Some(settings.clone()))));
    if context.0.peek().as_ref() != Some(&settings) {
        context.0.set(Some(settings));
    }
    let group_id = id.clone();
    let mount_id = id.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let label_id = format!("{id}-label");
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let status = status.map(|mut status| {
        if status
            .message
            .as_ref()
            .is_some_and(|message| !message.is_empty())
        {
            status
                .message_id
                .get_or_insert_with(|| format!("{id}-status"));
        } else {
            status.message_id = None;
        }
        status
    });
    let form_layout = try_consume_context::<FormLayoutContext>().map(|context| context());
    let is_effectively_required = !is_optional
        && (is_required
            || form_layout.as_ref().is_some_and(|layout| {
                layout.default_optionality == Some(FormOptionality::Required)
            }));
    let (class, style) = if try_consume_context::<InputGroupInternalContext>().is_some()
        || form_layout
            .is_some_and(|layout| layout.direction == FormLayoutDirection::HorizontalLabels)
    {
        (class, style)
    } else {
        (
            format!("{class} {container_class}"),
            if style.is_empty() || container_style.is_empty() {
                style + &container_style
            } else {
                format!("{style};{container_style}")
            },
        )
    };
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
        reason_id.as_deref(),
    ]);
    // The caller's ARIA state describes the group; only is_disabled changes the controls.
    let aria_disabled = if is_disabled {
        Some("true".to_owned())
    } else {
        attributes
            .iter()
            .filter(|attr| attr.name == "aria-disabled")
            .find_map(|attr| match &attr.value {
                AttributeValue::Text(text) => Some(text.clone()),
                AttributeValue::Bool(value) => Some(value.to_string()),
                _ => None,
            })
    };
    let orientation = match orientation {
        RadioListOrientation::Vertical => "vertical",
        RadioListOrientation::Horizontal => "horizontal",
    };
    let size_name = match size {
        IndicatorSize::Small => "sm",
        IndicatorSize::Medium => "md",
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
                    | "aria-invalid"
                    | "aria-required"
                    | "data-orientation"
                    | "data-size"
                    | "data-astryx-radio-list"
                    | "data-astryx-feedback-id"
                    | "data-astryx-rendered-tooltip"
                    | "onmounted"
                    | "aria-disabled"
            )
        })
        .collect::<Vec<_>>();
    rsx! {
        Field { label, input_id: id, label_id, is_group_label: true, is_label_hidden, is_optional, is_required, is_disabled,
            description, description_id, status, label_tooltip, width, class, style, status_variant: FieldStatusPlacement::Detached,
            div { class: "astryx-radio-list {control_class}", style: (!control_style.is_empty()).then_some(control_style),
                role: "radiogroup", "data-orientation": orientation, "data-size": size_name,
                "aria-labelledby": labelled_by, "aria-describedby": described_by,
                "aria-invalid": is_invalid.then_some("true"), "aria-required": is_effectively_required.then_some("true"),
                "aria-disabled": aria_disabled, "data-astryx-radio-list": group_id.clone(),
                "data-astryx-feedback-id": group_id, "data-astryx-rendered-tooltip": reason_id.is_some().then_some(""),
                onmounted: move |event| {
                    if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                    let eval = document::eval(include_str!("sync_radios.js"));
                    let _ = eval.send(mount_id.clone());
                    controller.set(Some(eval));
                    tooltip_mounted.call(event);
                },
                ..attributes, {children}
            }
            {tooltip}
        }
    }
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
