use std::future::Future;
use std::pin::Pin;

use dioxus::core::{current_scope_id, schedule_update};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, FocusOptions, HtmlElement};

use crate::field::input_clear_button::InputClearButton;
use crate::field::text_entry_traits::autocorrect_attribute;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::{FormLayoutContext, FormOptionality};
use crate::i18n::use_message;
use crate::icon::{Icon, IconSize};
use crate::tooltip::use_tooltip::tooltip_element;
use crate::utils::is_renderable::is_renderable;
use crate::{
    AutoCapitalize, ElementSize, EnterKeyHint, Field, FieldStatusInput, FieldStatusPlacement,
    InputMode, InputStatusType, SizeValue, Spinner, SpinnerSize, VisuallyHidden, use_size,
};

#[cfg(target_arch = "wasm32")]
use super::form_reset::use_form_reset;
use super::tooltip::{StatusTooltip, use_text_input_tooltip};

/// Caller-owned async work for a requested input value.
pub type TextInputChangeAction = Callback<String, Pin<Box<dyn Future<Output = ()>>>>;

struct PendingChange {
    latest: String,
    count: usize,
}

/// Native single-line input types supported by TextInput.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TextInputType {
    #[default]
    Text,
    Password,
    Email,
    Search,
    Tel,
    Url,
}

impl TextInputType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Password => "password",
            Self::Email => "email",
            Self::Search => "search",
            Self::Tel => "tel",
            Self::Url => "url",
        }
    }
}

/// A controlled native single-line field with a visible or visually hidden label.
#[component]
pub fn TextInput(
    label: String,
    value: String,
    /// Receives the value entered by the user.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
    /// Receives the same value with event cancellation, for both typing and Clear.
    /// Call `prevent_default` on this event to skip `change_action`.
    #[props(default)]
    on_change_event: Option<EventHandler<Event<String>>>,
    /// Runs after the change callbacks, optimistically displaying the latest
    /// request until pending work settles. Commit accepted values via `value`.
    #[props(default)]
    change_action: Option<TextInputChangeAction>,
    /// Invoked for Enter outside of IME conversion.
    #[props(default)]
    on_enter: Option<EventHandler<()>>,
    /// Invoked for ordinary and composing keydowns when not disabled.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] input_type: TextInputType,
    #[props(default)] id: Option<String>,
    #[props(default)] html_name: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] autocomplete: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: FieldStatusPlacement,
    /// Show status feedback on the trailing icon instead of below the field.
    /// Overrides `status_variant` without changing the shared Field placement API.
    #[props(default)]
    has_status_tooltip: bool,
    #[props(default)] start_icon: Option<Element>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_disabled: bool,
    /// Explanation shown when the disabled control is hovered or focused.
    #[props(default)]
    disabled_message: Option<String>,
    #[props(default)] is_read_only: bool,
    /// Shows progress for a caller-owned operation without preventing editing.
    #[props(default)]
    is_loading: bool,
    /// Native keyboard hints. Unset traits are left to the browser.
    #[props(default)]
    enter_key_hint: Option<EnterKeyHint>,
    #[props(default)] input_mode: Option<InputMode>,
    #[props(default)] auto_capitalize: Option<AutoCapitalize>,
    #[props(default)] has_auto_correct: Option<bool>,
    #[props(default)] has_spell_check: Option<bool>,
    #[props(default)] has_auto_focus: bool,
    /// Offers a clear action for nonempty, editable values.
    #[props(default)]
    has_clear: bool,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let owner = use_hook(|| format!("astryx-text-input-{}", current_scope_id().0));
    let id = id.unwrap_or_else(|| owner.clone());
    let input_id = id.clone();
    let size = use_size(size).as_str();
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let severity = status.as_ref().map(|status| status.status_type);
    // Detached messages supply their own glyph through FieldStatus.
    let control_status =
        severity.filter(|_| has_status_tooltip || status_variant == FieldStatusPlacement::Attached);
    let status_anchor = format!("{owner}-status");
    let status_message = status
        .as_ref()
        .and_then(|status| status.message.as_deref())
        .filter(|text| !text.trim().is_empty() && has_status_tooltip)
        .map(str::to_owned);
    let status_id = status
        .as_ref()
        .filter(|status| status.message.as_ref().is_some_and(|text| !text.is_empty()))
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let status_id = if has_status_tooltip {
        status_message
            .as_ref()
            .map(|_| format!("{status_anchor}-tooltip"))
    } else {
        status_id
    };
    let disabled_anchor = format!("{owner}-disabled");
    let disabled_message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let disabled_id = disabled_message
        .as_ref()
        .map(|_| format!("{disabled_anchor}-tooltip"));
    let disabled_tooltip_mount =
        use_text_input_tooltip(&disabled_anchor, disabled_message.as_deref(), false);
    let descriptions = [
        description_id.as_deref(),
        status_id.as_deref(),
        disabled_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let is_effectively_required = !is_optional
        && (is_required
            || try_consume_context::<FormLayoutContext>().is_some_and(|context| {
                context().default_optionality == Some(FormOptionality::Required)
            }));
    let start_icon = start_icon.filter(is_renderable);
    let name = if is_disabled { None } else { html_name };
    let can_edit = !is_disabled && !is_read_only;
    let mut pending = use_signal(|| None::<PendingChange>);
    let is_busy = is_loading || pending.read().is_some();
    let displayed = pending
        .read()
        .as_ref()
        .filter(|_| can_edit)
        .map_or_else(|| value, |change| change.latest.clone());
    let should_show_clear = has_clear && !displayed.is_empty() && can_edit;
    let clear_label = should_show_clear.then(|| {
        use_message("@astryx.textInput.clearLabel", "Clear {label}").replace("{label}", &label)
    });
    let mut input_node = use_signal(|| None::<MountedEvent>);
    let mut is_composing = use_signal(|| false);
    let restore_value = schedule_update();
    #[cfg(target_arch = "wasm32")]
    let mount_reset = use_form_reset(restore_value.clone());
    let restore_on_composition_end = restore_value.clone();
    let request_change = use_callback(move |event: Event<String>| {
        if can_edit {
            if let Some(handler) = on_change {
                handler.call(event.data().as_ref().clone());
            }
            if let Some(handler) = on_change_event {
                handler.call(event.clone());
            }
            if let Some(action) = change_action
                && event.default_action_enabled()
            {
                let count = pending.peek().as_ref().map_or(0, |change| change.count);
                let next = event.data().as_ref().clone();
                pending.set(Some(PendingChange {
                    latest: next.clone(),
                    count: count + 1,
                }));
                spawn(async move {
                    action.call(next).await;
                    // Older completions must not replace a more recent edit.
                    let mut pending = pending.write();
                    if let Some(change) = pending.as_mut() {
                        change.count -= 1;
                        if change.count == 0 {
                            *pending = None;
                        }
                    }
                });
                return;
            }
        }
        if !*is_composing.peek() {
            // Reapply the controlled value even when the caller keeps it unchanged.
            restore_value();
        }
    });
    let loading_message = use_message("@astryx.spinner.loading", "Loading");
    rsx! {
        Field { class: format!("astryx-text-input-field {class}"), style, width,
            label, input_id: id, description, description_id, label_tooltip,
            status: if has_status_tooltip { None } else { status }, status_variant,
            is_label_hidden, is_required, is_optional, is_disabled,
            div { class: "astryx-text-input", "data-size": size, "data-status": severity.map(InputStatusType::as_str),
                "data-astryx-text-input-tip": disabled_anchor.clone(), "data-astryx-rendered-tooltip": "",
                onmounted: disabled_tooltip_mount,
                "data-disabled": is_disabled.then_some("true"), "data-has-clear": has_clear.then_some("true"),
                if let Some(icon) = start_icon {
                    span { class: "astryx-text-input__icon", "aria-hidden": "true", {icon} }
                }
                input { class: "astryx-text-input-control", id: input_id, name, placeholder, autocomplete,
                    r#type: input_type.as_str(), readonly: is_disabled || is_read_only,
                    enterkeyhint: enter_key_hint.map(EnterKeyHint::as_str),
                    inputmode: input_mode.map(InputMode::as_str),
                    autocapitalize: auto_capitalize.map(AutoCapitalize::as_str),
                    autocorrect: has_auto_correct.map(autocorrect_attribute),
                    spellcheck: has_spell_check.map(|enabled| enabled.to_string()), autofocus: has_auto_focus,
                    "data-autofocus": has_auto_focus.then_some("true"),
                    "aria-busy": is_busy.then_some("true"),
                    "aria-required": is_effectively_required.then_some("true"), "aria-disabled": is_disabled.then_some("true"),
                    "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                    "aria-describedby": (!descriptions.is_empty()).then_some(descriptions),
                    value: displayed,
                    onmounted: move |event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        mount_reset.call(event.clone());
                        if has_auto_focus {
                            // The native attribute may be ignored once another control has focus.
                            focus_input(&event);
                        }
                        input_node.set(Some(event));
                    },
                    oncompositionstart: move |_| is_composing.set(true),
                    oncompositionend: move |_| {
                        is_composing.set(false);
                        restore_on_composition_end();
                    },
                    onkeydown: move |event| {
                        if is_disabled {
                            if event.key() == Key::Enter { event.prevent_default(); }
                            return;
                        }
                        if event.key() == Key::Enter && !*is_composing.peek() && !is_ime_key(&event)
                            && let Some(handler) = on_enter {
                            handler.call(());
                        }
                        if let Some(handler) = onkeydown { handler.call(event); }
                    },
                    oninput: move |event: FormEvent| request_change.call(event.map(FormData::value)),
                }
                if is_busy {
                    span { class: "astryx-text-input__loading", Spinner { size: SpinnerSize::Small, is_decorative: true } }
                }
                if let Some(clear_label) = clear_label {
                    InputClearButton { label: clear_label,
                        onclick: move |event: MouseEvent| {
                            let input = input_node.peek().clone();
                            request_change.call(event.map(|_| String::new()));
                            if let Some(input) = input { focus_input(&input); }
                        },
                    }
                }
                if let Some(severity) = control_status {
                    if let Some(message) = status_message {
                        StatusTooltip { anchor: status_anchor, severity, message }
                    } else {
                        Icon { icon: status_icon(severity), size: IconSize::Small,
                            class: "astryx-text-input__status-icon", color: "var(--_text-input-border)" }
                    }
                }
            }
            {tooltip_element(&disabled_anchor, disabled_message.as_deref())}
            VisuallyHidden { role: "status", "aria-atomic": "true", if is_busy { "{loading_message}" } }
        }
    }
}

fn is_ime_key(event: &KeyboardEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    if event
        .downcast::<web_sys::KeyboardEvent>()
        .is_some_and(|event| event.key_code() == 229)
    {
        // Safari can report the conversion key before isComposing is set.
        return true;
    }
    event.is_composing()
}

fn focus_input(input: &MountedEvent) {
    #[cfg(target_arch = "wasm32")]
    if let Some(element) = input
        .data()
        .downcast::<DomElement>()
        .and_then(|node| node.dyn_ref::<HtmlElement>())
    {
        // Stay inside the activation for WebKit. Button's touch band can click
        // with detail == 0, so don't infer keyboard activation from that value.
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = element.focus_with_options(&options);
        return;
    }
    let input = input.data();
    spawn(async move {
        let _ = input.set_focus(true).await;
    });
}
