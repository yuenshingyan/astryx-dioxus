use std::future::Future;
use std::pin::Pin;

use dioxus::core::{current_scope_id, schedule_update};
use dioxus::prelude::*;

use crate::field::text_entry_traits::autocorrect_attribute;
use crate::field_status::status_icon;
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::use_message;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::utils::is_renderable::is_renderable;
use crate::{
    AutoCapitalize, ElementSize, EnterKeyHint, Field, FieldStatusInput, FieldStatusPlacement, Icon,
    IconSize, InputMode, InputStatusType, SizeValue, Spinner, SpinnerSize, VisuallyHidden,
    use_size,
};

/// Caller-owned async work for a text edit, receiving the proposed value and native input event.
pub type TextAreaChangeAction = Callback<(String, FormEvent), Pin<Box<dyn Future<Output = ()>>>>;

/// A labeled, controlled, native multiline text field.
#[component]
pub fn TextArea(
    label: String,
    value: String,
    /// Requests an updated value after native input.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
    /// Receives the input event after `on_change`. Call `prevent_default` to skip `change_action`.
    #[props(default)]
    on_change_event: Option<EventHandler<FormEvent>>,
    /// Runs after the change callbacks. The proposed value is displayed until the action settles.
    #[props(default)]
    change_action: Option<TextAreaChangeAction>,
    #[props(default)] id: Option<String>,
    #[props(default)] html_name: Option<String>,
    /// Native browser autocomplete hint; does not modify the controlled value.
    #[props(default)]
    autocomplete: Option<String>,
    /// Whether the browser checks spelling in the field.
    #[props(default = true)]
    has_spell_check: bool,
    /// Whether the touch keyboard corrects words. Omit to use the browser default.
    #[props(default)]
    has_auto_correct: Option<bool>,
    /// Native Return key label hint. Enter still inserts a line break.
    #[props(default)]
    enter_key_hint: Option<EnterKeyHint>,
    /// Requests a touch keyboard without restricting what can be entered.
    #[props(default)]
    input_mode: Option<InputMode>,
    /// Native capitalization hint. Omit to use the browser default.
    #[props(default)]
    auto_capitalize: Option<AutoCapitalize>,
    /// Requests native autofocus, including when opened within a Dialog.
    #[props(default)]
    has_auto_focus: bool,
    /// Receives the native paste event before the browser inserts the text.
    #[props(default)]
    onpaste: Option<EventHandler<ClipboardEvent>>,
    #[props(default)] onfocus: Option<EventHandler<FocusEvent>>,
    #[props(default)] onblur: Option<EventHandler<FocusEvent>>,
    /// Receives the mounted textarea for native operations such as focusing it.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Receives keyboard events without changing the default Enter behavior.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: FieldStatusPlacement,
    #[props(default)] start_icon: Option<Element>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_disabled: bool,
    /// Explains why a disabled textarea is unavailable on hover or keyboard focus.
    #[props(default)]
    disabled_message: Option<String>,
    #[props(default)] is_read_only: bool,
    /// Show progress for a caller-owned operation without preventing editing.
    #[props(default)]
    is_loading: bool,
    /// Native UTF-16 limit. It does not truncate a caller-supplied value or validate submissions.
    #[props(default)]
    html_max_length: Option<u32>,
    #[props(default = 3)] rows: u32,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let generated_id = use_hook(|| format!("astryx-text-area-{}", current_scope_id().0));
    let id = id.unwrap_or_else(|| generated_id.clone());
    let input_id = id.clone();
    let size = use_size(size).as_str();
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let severity = status.as_ref().map(|status| status.status_type);
    let status_id = status
        .as_ref()
        .filter(|status| status.message.as_ref().is_some_and(|text| !text.is_empty()))
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let inline_status = severity.filter(|_| status_variant == FieldStatusPlacement::Attached);
    let disabled_reason = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let reason_anchor = format!("{generated_id}-disabled");
    let reason_id = disabled_reason
        .as_ref()
        .map(|_| format!("{reason_anchor}-tooltip"));
    let reason_mounted = use_feedback_controller(
        PressFeedbackConfig {
            id: reason_anchor.clone(),
            label: label.clone(),
            tooltip: disabled_reason.clone(),
            is_icon_only: false,
            is_loading: false,
            is_disabled,
        },
        false,
        reason_id.is_some(),
    );
    let reason_tooltip = tooltip_element(&reason_anchor, disabled_reason.as_deref());
    let descriptions = [
        description_id.as_deref(),
        status_id.as_deref(),
        reason_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let is_required = is_required && !is_optional;
    let is_effectively_required = use_resolved_required(is_required, is_optional);
    let start_icon = start_icon.filter(is_renderable);
    let has_start_icon = start_icon.is_some();
    let name = if is_disabled { None } else { html_name };
    let rows = rows.max(1);
    let can_edit = !is_disabled && !is_read_only;
    let mut edit_sequence = use_signal(|| 0_u64);
    let mut optimistic_edit = use_signal(|| None::<String>);
    let displayed_value = optimistic_edit()
        .filter(|_| can_edit)
        .unwrap_or_else(|| value.clone());
    let is_busy = is_loading || displayed_value != value;
    let loading_message = use_message("@astryx.spinner.loading", "Loading");
    let mut is_composing = use_signal(|| false);
    let restore_value = schedule_update();
    let restore_on_composition_end = restore_value.clone();
    let handle_input = move |event: FormEvent| {
        if can_edit {
            let proposed = event.value();
            if let Some(handler) = on_change {
                handler.call(proposed.clone());
            }
            if let Some(handler) = on_change_event {
                handler.call(event.clone());
            }
            if let Some(action) = change_action.filter(|_| event.default_action_enabled()) {
                let edit = edit_sequence.peek().wrapping_add(1);
                edit_sequence.set(edit);
                optimistic_edit.set(Some(proposed.clone()));
                spawn(async move {
                    action.call((proposed, event)).await;
                    // An older completion must not discard a newer in-flight edit.
                    if *edit_sequence.peek() == edit {
                        optimistic_edit.set(None);
                    }
                });
                return;
            }
        }
        if !*is_composing.peek() {
            // Repair the native value even when the caller declines an edit.
            restore_value();
        }
    };
    // HTML strips one leading newline when parsing a textarea's initial content.
    let initial_text = if displayed_value.starts_with('\n') {
        format!("\n{displayed_value}")
    } else {
        displayed_value.clone()
    };
    rsx! {
        Field { class: format!("astryx-text-area-field {class}"), style, width,
            label, input_id: id, description, description_id, label_tooltip, status, status_variant,
            is_label_hidden, is_required, is_optional, is_disabled,
            div { class: "astryx-text-area", "data-size": size, "data-status": severity.map(InputStatusType::as_str),
                "data-has-icon": has_start_icon.then_some("true"), "data-disabled": is_disabled.then_some("true"),
                "data-readonly": (!is_disabled && is_read_only).then_some("true"),
                "data-loading": is_busy.then_some("true"),
                "data-has-status-icon": inline_status.is_some().then_some("true"),
                "data-astryx-feedback-id": reason_id.as_ref().map(|_| reason_anchor),
                "data-astryx-rendered-tooltip": reason_id.is_some().then_some(""),
                onmounted: reason_mounted,
                if let Some(icon) = start_icon {
                    span { class: "astryx-text-area__icon", "aria-hidden": "true", {icon} }
                }
                textarea { class: "astryx-text-area-control", id: input_id, name, placeholder, rows,
                    maxlength: html_max_length, readonly: is_disabled || is_read_only,
                    autocomplete, spellcheck: has_spell_check.to_string(),
                    autocorrect: has_auto_correct.map(autocorrect_attribute),
                    enterkeyhint: enter_key_hint.map(EnterKeyHint::as_str),
                    inputmode: input_mode.map(InputMode::as_str),
                    autocapitalize: auto_capitalize.map(AutoCapitalize::as_str),
                    autofocus: has_auto_focus,
                    "data-autofocus": has_auto_focus.then_some("true"),
                    "aria-required": is_effectively_required.then_some("true"), "aria-disabled": is_disabled.then_some("true"),
                    "aria-busy": is_busy.then_some("true"),
                    "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                    "aria-describedby": (!descriptions.is_empty()).then_some(descriptions),
                    value: displayed_value,
                    onmounted: move |event| { if let Some(handler) = onmounted { handler.call(event); } },
                    onkeydown: move |event| {
                        if !is_disabled && let Some(handler) = onkeydown { handler.call(event); }
                    },
                    oncompositionstart: move |_| is_composing.set(true),
                    oncompositionend: move |_| {
                        is_composing.set(false);
                        restore_on_composition_end();
                    },
                    onfocus: move |event| { if let Some(handler) = onfocus { handler.call(event); } },
                    onblur: move |event| { if let Some(handler) = onblur { handler.call(event); } },
                    onpaste: move |event| {
                        if is_disabled { event.prevent_default(); }
                        else if let Some(handler) = onpaste { handler.call(event); }
                    },
                    oninput: handle_input,
                    "{initial_text}"
                }
                if is_busy {
                    span { class: "astryx-text-area__loading", Spinner { size: SpinnerSize::Small, is_decorative: true } }
                }
                if let Some(severity) = inline_status {
                    Icon { icon: status_icon(severity), size: IconSize::Medium,
                        class: "astryx-text-area__status-icon", color: "var(--_textarea-border)" }
                }
            }
            {reason_tooltip}
            VisuallyHidden { role: "status", "aria-atomic": "true", if is_busy { "{loading_message}" } }
        }
    }
}
