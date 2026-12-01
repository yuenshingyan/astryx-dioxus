use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;

use astryx_dioxus::{
    CheckboxIndicatorState, CheckboxInput, CheckboxInputLabelIcon, Divider, FieldStatusInput,
    IndicatorSize, InputStatusType, SpacingStep, Stack, StackDirection,
};

fn state(checked: bool) -> CheckboxIndicatorState {
    if checked {
        CheckboxIndicatorState::Checked
    } else {
        CheckboxIndicatorState::Unchecked
    }
}

#[component]
pub(super) fn CheckboxInputExamples() -> Element {
    let mut choices = use_signal(|| [true, false, true, false]);
    let mut checked = use_signal(|| true);
    let mut unchecked = use_signal(|| false);
    let mut mixed = use_signal(|| CheckboxIndicatorState::Indeterminate);
    let mut statuses = use_signal(|| [false, true, true]);
    let mut showcase = use_signal(|| {
        [
            CheckboxIndicatorState::Checked,
            CheckboxIndicatorState::Unchecked,
            CheckboxIndicatorState::Indeterminate,
        ]
    });
    let mut is_loading = use_signal(|| false);
    let mut backup = use_signal(|| false);
    let count = choices.read().iter().filter(|&&checked| checked).count();
    let all = match count {
        0 => CheckboxIndicatorState::Unchecked,
        4 => CheckboxIndicatorState::Checked,
        _ => CheckboxIndicatorState::Indeterminate,
    };
    rsx! {
        section { id: "checkbox-input-examples",
            h2 { "CheckboxInput" }
            h3 { "CheckboxInput — States" }
            form { id: "checkbox-preview-form",
                Stack { direction: StackDirection::Vertical, gap: SpacingStep::Four,
                    CheckboxInput { label: "Checked", html_name: "checked-choice", value: state(checked()),
                        description: "This checkbox is currently on.", on_change: move |next| checked.set(next), }
                    CheckboxInput { id: "checkbox-unchecked", label: "Unchecked", value: state(unchecked()),
                        description: "This checkbox is currently off.", on_change: move |next| unchecked.set(next), }
                    CheckboxInput { id: "checkbox-disabled", label: "Disabled", value: CheckboxIndicatorState::Unchecked,
                        is_disabled: true, is_required: true, html_name: "disabled-choice", description: "This checkbox cannot be changed.",
                        disabled_message: "This option is managed by your administrator.", }
                    CheckboxInput { label: "Indeterminate", value: mixed(),
                        description: "This checkbox represents a partial selection.", on_change: move |next| mixed.set(state(next)), }
                }
            }
            h3 { "CheckboxInput" }
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Two,
                for (index, (id, label, description)) in [
                    ("checkbox-showcase-on", "Checked", "Initially on."),
                    ("checkbox-showcase-off", "Unchecked", "Initially off."),
                    ("checkbox-showcase-mixed", "Indeterminate", "Initially a partial selection. Activate to check it."),
                ].into_iter().enumerate() {
                    CheckboxInput { key: "{id}", id, label, description, value: showcase.read()[index],
                        on_change: move |checked| showcase.write()[index] = state(checked),
                    }
                }
            }
            h3 { "Loading" }
            CheckboxInput { id: "checkbox-loading", label: "Include backups", value: state(backup()),
                is_loading: is_loading(), on_change: move |checked| backup.set(checked),
            }
            button { id: "checkbox-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            h3 { "CheckboxInput — Indeterminate" }
            div { id: "checkbox-notification-choices",
                Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three,
                    CheckboxInput { id: "checkbox-select-all", label: "Select all notifications", value: all,
                        description: format!("{count} of 4 enabled"), on_change: move |checked| choices.set([checked; 4]),
                    }
                    Divider {}
                    for (index, label) in ["Email notifications", "Push notifications", "SMS alerts", "Slack messages"].into_iter().enumerate() {
                        CheckboxInput { key: "{label}", label, value: state(choices.read()[index]), on_change: move |checked| choices.write()[index] = checked }
                    }
                }
            }
            h3 { "CheckboxInput — Status" }
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Four,
                for (index, (id, label, description, status_type, message)) in [
                    ("checkbox-error", "Error", "Required field that has not been accepted.", InputStatusType::Error, "You must accept the terms to continue."),
                    ("checkbox-warning", "Warning", "Enabled setting with a side effect to be aware of.", InputStatusType::Warning, "This data may be shared with partners."),
                    ("checkbox-success", "Success", "Confirmed setting that has been verified.", InputStatusType::Success, "Your email has been verified."),
                ].into_iter().enumerate() {
                    CheckboxInput { key: "{id}", id, label, description, value: state(statuses.read()[index]),
                        status: FieldStatusInput { status_type, message: Some(message.to_owned()), message_id: None },
                        on_change: move |next| statuses.write()[index] = next,
                    }
                }
            }
            CheckboxInputActionExample {}
        }
    }
}

#[component]
fn CheckboxInputActionExample() -> Element {
    let mut value = use_signal(|| CheckboxIndicatorState::Indeterminate);
    let mut completion = use_signal(|| None::<document::Eval>);
    let mut mounted = use_signal(|| None::<MountedEvent>);
    let mut has_focus = use_signal(|| false);
    let mut should_veto = use_signal(|| false);
    let mut request = use_signal(|| None::<(bool, bool)>);
    let mut request_count = use_signal(|| 0_u32);
    let request_text = request().map(|(value, event_value)| format!("{value}:{event_value}"));
    use_drop(move || {
        if let Some(eval) = *completion.peek() {
            let _ = eval.send(false);
        }
    });
    rsx! {
        h3 { "Async change" }
        form { id: "checkbox-action-form", "data-has-focus": has_focus().to_string(),
            "data-request": request_text, "data-request-count": request_count().to_string(),
            div { id: "checkbox-action-target", style: "padding: 32px; position: relative;",
                CheckboxInput { id: "checkbox-action", label: "Sync preferences", html_name: "sync", value: value(),
                    size: IndicatorSize::Small, label_icon: CheckboxInputLabelIcon::Name("calendar".into()),
                    onmounted: move |event| mounted.set(Some(event)),
                    onfocus: move |_| has_focus.set(true), onblur: move |_| has_focus.set(false),
                    on_change_event: move |(next, event): (bool, FormEvent)| {
                        request.set(Some((next, event.checked())));
                        request_count += 1;
                        if should_veto() { event.prevent_default(); }
                    },
                    change_action: move |(next, event): (bool, FormEvent)| -> Pin<Box<dyn Future<Output = ()>>> {
                        let is_requested = *request.peek() == Some((next, event.checked()));
                        Box::pin(async move {
                            // Manual settlement keeps the pending state reproducible without a request.
                            let eval = document::eval("return await dioxus.recv();");
                            completion.set(Some(eval));
                            if matches!(eval.join::<bool>().await, Ok(true)) && is_requested {
                                value.set(state(next));
                            }
                            completion.set(None);
                        })
                    },
                }
            }
            CheckboxInput { id: "checkbox-read-only", label: "Keep local preferences", html_name: "local",
                value: CheckboxIndicatorState::Checked, is_read_only: true,
            }
            button { id: "checkbox-focus-action", r#type: "button", onclick: move |_| {
                let event = (*mounted.peek()).clone();
                async move {
                    if let Some(event) = event { let _ = event.data().set_focus(true).await; }
                }
            }, "Focus sync preferences" }
            button { id: "checkbox-veto-action", r#type: "button", "aria-pressed": should_veto().to_string(),
                onclick: move |_| should_veto.toggle(), "Prevent the change action"
            }
            button { id: "checkbox-accept-action", r#type: "button", disabled: completion().is_none(),
                onclick: move |_| { if let Some(eval) = *completion.peek() { let _ = eval.send(true); } },
                "Save preference"
            }
            button { id: "checkbox-decline-action", r#type: "button", disabled: completion().is_none(),
                onclick: move |_| { if let Some(eval) = *completion.peek() { let _ = eval.send(false); } },
                "Keep previous preference"
            }
        }
    }
}
