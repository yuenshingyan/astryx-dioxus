use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::FormLayoutContext;
use crate::hooks::use_resolved_required::use_resolved_required;
#[cfg(target_arch = "wasm32")]
use crate::i18n::use_locale;
use crate::i18n::use_message;
use crate::icon::{Icon, IconSize};
use crate::{
    EntryErrorBehavior, Field, FieldStatusInput, FieldStatusPlacement, InputStatusType, SizeValue,
    VisuallyHidden, use_size,
};

#[cfg(target_arch = "wasm32")]
use super::native::{WheelListener, focus, input_element, symbols};
use super::number_input_commit::{Bounds, Commit, Rejection};
#[cfg(not(target_arch = "wasm32"))]
use super::number_parser::NumberSymbols;
use super::number_parser::parse_number;

#[derive(Clone, Default)]
enum Entry {
    #[default]
    Pristine,
    Editing(String),
    Retained(String),
    Rejected {
        text: String,
        reason: Rejection,
        has_blurred: bool,
    },
}

impl Entry {
    fn text(&self) -> Option<&str> {
        match self {
            Self::Pristine => None,
            Self::Editing(text) | Self::Retained(text) | Self::Rejected { text, .. } => Some(text),
        }
    }

    fn posts_committed(&self) -> bool {
        matches!(
            self,
            Self::Retained(_)
                | Self::Rejected {
                    has_blurred: true,
                    ..
                }
        )
    }
}

/// Controlled numeric spinbutton. Text is drafted until Enter or blur;
/// keyboard and wheel steps change the value immediately.
#[component]
pub fn NumberInput(
    label: String,
    value: Option<f64>,
    #[props(default)] on_change: Option<EventHandler<Option<f64>>>,
    #[props(default)] min: Option<f64>,
    #[props(default)] max: Option<f64>,
    #[props(default)] step: Option<f64>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] description: Option<String>,
    /// Visible units that describe the input without changing its numeric value.
    /// Clicking the units focuses the input unless it is disabled.
    #[props(default)]
    units: Option<String>,
    /// Caller-owned validation status, independent of native constraints.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// Display the status attached to the input or below it as a separate message.
    #[props(default)]
    status_variant: FieldStatusPlacement,
    #[props(default)] html_name: Option<String>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_required: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_read_only: bool,
    /// Show a clear action for populated, editable values.
    #[props(default)]
    has_clear: bool,
    /// Accessible name of the clear action. Defaults to `Clear {label}`.
    #[props(default)]
    clear_label: Option<String>,
    #[props(default)] is_label_hidden: bool,
) -> Element {
    let id = use_hook(|| format!("astryx-number-input-{}", current_scope_id().0));
    let size = use_size(None).as_str();
    let mut entry = use_signal(Entry::default);
    let mut previous_value = use_signal(|| value);
    let mut is_focused = use_signal(|| false);
    let mut input_node = use_signal(|| None::<MountedEvent>);
    #[cfg(target_arch = "wasm32")]
    let number_symbols = symbols(&use_locale()).unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    let number_symbols = NumberSymbols::default();
    #[cfg(target_arch = "wasm32")]
    let mut wheel = use_signal(|| None::<WheelListener>);
    let bounds = Bounds { min, max };
    let is_editable = !is_disabled && !is_read_only;
    let is_effectively_required = use_resolved_required(is_required, false);
    let entry_error_behavior = try_consume_context::<FormLayoutContext>()
        .and_then(|context| context().default_entry_error_behavior)
        .unwrap_or(EntryErrorBehavior::Complete);

    use_effect(use_reactive(
        (&value, &bounds, &is_editable, &number_symbols),
        move |(value, bounds, is_editable, number_symbols)| {
            let has_value_changed = *previous_value.peek() != value;
            previous_value.set(value);
            let current = entry.peek().clone();
            if !is_editable {
                if !matches!(current, Entry::Pristine) {
                    entry.set(Entry::Pristine);
                }
            } else if has_value_changed
                && matches!(current, Entry::Rejected { .. } | Entry::Retained(_))
            {
                entry.set(Entry::Pristine);
            } else if let Entry::Rejected {
                text,
                reason,
                has_blurred,
            } = current
            {
                match bounds.judge(&text, number_symbols) {
                    Ok(_) if has_blurred => entry.set(Entry::Retained(text)),
                    Ok(_) => entry.set(Entry::Editing(text)),
                    Err(next) if reason != next => entry.set(Entry::Rejected {
                        text,
                        reason: next,
                        has_blurred,
                    }),
                    Err(_) => {}
                }
            }
        },
    ));

    let mut commit = move |has_blurred| {
        if !is_editable {
            return;
        }
        let current = entry.peek().clone();
        let Some(text) = current.text() else { return };
        // Neither policy can declare a number complete before Enter or blur.
        let decision = match entry_error_behavior {
            EntryErrorBehavior::Complete | EntryErrorBehavior::BlurOrEnter => {
                bounds.judge(text, number_symbols)
            }
        };
        match decision {
            Ok(decision) => {
                let (next, was_clamped) = match decision {
                    Commit::Empty => (None, false),
                    Commit::Number { value, was_clamped } => (Some(value), was_clamped),
                };
                // A successful Enter leaves the user's spelling in place until blur,
                // except when showing a clamp is needed to explain the changed number.
                if has_blurred || was_clamped {
                    entry.set(Entry::Pristine);
                } else if !matches!(current, Entry::Editing(_)) {
                    entry.set(Entry::Editing(text.to_owned()));
                }
                if next != value
                    && (next.is_some() || has_clear)
                    && let Some(handler) = on_change
                {
                    handler.call(next);
                }
            }
            Err(reason) => entry.set(Entry::Rejected {
                text: text.to_owned(),
                reason,
                has_blurred: has_blurred || current.posts_committed(),
            }),
        }
    };
    let step_number = use_callback(move |direction: f64| {
        if !is_editable {
            return;
        }
        let current = entry.peek().clone();
        let base = match current.text().map(str::trim) {
            None => value,
            Some("") => None,
            Some(text) => parse_number(text, number_symbols)
                .filter(|number| {
                    min.is_none_or(|min| *number >= min) && max.is_none_or(|max| *number <= max)
                })
                .or(value),
        };
        let next = bounds.step(base, step.unwrap_or(1.0), direction);
        let Some(next) = next else { return };
        entry.set(Entry::Pristine);
        if Some(next) != value
            && let Some(handler) = on_change
        {
            handler.call(Some(next));
        }
    });

    if [value, min, max, step]
        .into_iter()
        .flatten()
        .any(|n| !n.is_finite())
        || step.is_some_and(|step| step <= 0.0)
    {
        return VNode::empty();
    }
    let current = if is_editable {
        entry()
    } else {
        Entry::Pristine
    };
    let is_rejected = matches!(current, Entry::Rejected { .. });
    let posts_committed = current.posts_committed();
    let committed_value = value.map(|value| value.to_string()).unwrap_or_default();
    let display = current.text().map(str::to_owned).unwrap_or_else(|| {
        if is_focused()
            && let Some(value) = value
        {
            number_symbols.editable(value)
        } else {
            committed_value.clone()
        }
    });
    let has_caller_error = status.as_ref().is_some_and(|status| {
        status.status_type == InputStatusType::Error
            && status
                .message
                .as_ref()
                .is_some_and(|message| !message.is_empty())
    });
    let rejection_message =
        use_message("@astryx.numberInput.invalidNumber", "Enter a valid number.");
    let status = if is_rejected && !has_caller_error {
        Some(FieldStatusInput {
            status_type: InputStatusType::Error,
            message: Some(rejection_message.clone()),
            message_id: None,
        })
    } else {
        status
    };
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(|_| format!("{id}-description"));
    let severity = status.as_ref().map(|status| status.status_type);
    let status_id = status
        .as_ref()
        .filter(|status| {
            status
                .message
                .as_ref()
                .is_some_and(|message| !message.is_empty())
        })
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let units = units.filter(|text| !text.trim().is_empty());
    let has_units = units.is_some();
    let units_id = units.as_ref().map(|_| format!("{id}-units"));
    let described_by = [
        description_id.as_deref(),
        status_id.as_deref(),
        units_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let should_show_clear = has_clear && value.is_some() && is_editable;
    let clear_label = clear_label
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| {
            use_message("@astryx.numberInput.clearLabel", "Clear {label}")
                .replace("{label}", &label)
        });
    let name = if is_disabled || posts_committed {
        None
    } else {
        html_name.clone()
    };
    // Quote numeric ARIA values in SSR so `/>` cannot become part of the last value.
    let aria_min = min.map(|value| value.to_string());
    let aria_max = max.map(|value| value.to_string());
    let aria_now = value.map(|value| value.to_string());
    rsx! {
        Field { class: "astryx-number-input", label, input_id: id.clone(), is_label_hidden, is_disabled, is_required,
            width, description, description_id, status, status_variant,
            div { class: "astryx-number-input__entry", "data-size": size, "data-units": has_units.then_some("true"),
                "data-disabled": is_disabled.then_some("true"), "data-status": severity.map(InputStatusType::as_str),
                input { class: "astryx-number-input__control", id, r#type: "text", role: "spinbutton", inputmode: "decimal",
                    name, value: display, placeholder, required: is_required, readonly: is_read_only || is_disabled, disabled: is_disabled,
                    "aria-required": is_effectively_required.then_some("true"),
                    "aria-describedby": (!described_by.is_empty()).then_some(described_by),
                    "aria-invalid": (is_rejected || severity == Some(InputStatusType::Error)).then_some("true"),
                    "data-rejected": is_rejected.then_some("true"), "aria-valuemin": aria_min, "aria-valuemax": aria_max, "aria-valuenow": aria_now,
                    onmounted: move |event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(input) = input_element(&event) {
                            wheel.set(Some(WheelListener::new(input, step_number)));
                        }
                        input_node.set(Some(event));
                    },
                    oninput: move |event| {
                        if !is_editable { return; }
                        let text = event.value();
                        let current = entry.peek().clone();
                        let next = if let Entry::Rejected { reason, .. } = current
                            && bounds.judge(&text, number_symbols).is_err() {
                            Entry::Rejected { text, reason, has_blurred: false }
                        } else { Entry::Editing(text) };
                        entry.set(next);
                    },
                    onfocus: move |_| is_focused.set(true),
                    onblur: move |_| { commit(true); is_focused.set(false); },
                    onkeydown: move |event: KeyboardEvent| {
                        if event.is_composing() { return; }
                        match event.key() {
                            Key::Enter => commit(false),
                            Key::ArrowUp | Key::ArrowDown if is_editable && !event.modifiers().intersects(
                                Modifiers::ALT | Modifiers::CONTROL | Modifiers::META | Modifiers::SHIFT
                            ) => {
                                event.prevent_default();
                                step_number.call(if event.key() == Key::ArrowUp { 1.0 } else { -1.0 });
                            }
                            _ => {}
                        }
                    },
                }
                if posts_committed && let Some(html_name) = html_name {
                    input { r#type: "hidden", name: html_name, value: committed_value }
                }
                if let Some(units) = units {
                    span { id: units_id, class: "astryx-number-input__units",
                        onclick: move |_| { if !is_disabled { focus_input(input_node); } },
                        "{units}"
                    }
                }
                if should_show_clear {
                    InputClearButton { label: clear_label, onclick: move |_| {
                        entry.set(Entry::Pristine);
                        if let Some(handler) = on_change { handler.call(None); }
                        focus_input(input_node);
                    } }
                }
                if let Some(severity) = severity.filter(|_| status_variant == FieldStatusPlacement::Attached) {
                    Icon { icon: status_icon(severity), size: IconSize::Small,
                        class: "astryx-number-input__status-icon", color: "var(--_number-input-border)" }
                }
                // FieldStatus announces an unmasked rejection itself.
                VisuallyHidden { role: "alert",
                    if is_rejected && has_caller_error { "{rejection_message}" }
                }
            }
        }
    }
}

fn focus_input(input_node: Signal<Option<MountedEvent>>) {
    let Some(event) = input_node.peek().clone() else {
        return;
    };
    #[cfg(target_arch = "wasm32")]
    if let Some(input) = input_element(&event) {
        focus(&input);
        return;
    }
    spawn(async move {
        let _ = event.data().set_focus(true).await;
    });
}
