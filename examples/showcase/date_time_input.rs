use std::cell::RefCell;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Poll, Waker};

use dioxus::prelude::*;

use astryx_dioxus::{
    DateTimeInput, EntryErrorBehavior, FieldStatusInput, FormLayout, InputStatusType,
    InternationalizationProvider, SpacingStep, Stack, StackDirection, TimeInputHourFormat,
};

#[component]
pub(super) fn DateTimeInputExamples() -> Element {
    let mut meeting = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);
    let mut booked = use_signal(|| Some("2026-01-25T09:00".to_owned()));
    let mut preferred = use_signal(|| Some("2026-12-25T14:00".to_owned()));
    let mut confirmed = use_signal(|| Some("2026-03-10T10:30".to_owned()));
    let display = meeting().unwrap_or_else(|| "No date and time selected".to_owned());
    rsx! {
        section { id: "date-time-input-examples",
            h2 { "Date and Time Input" }
            form { onsubmit: move |event| event.prevent_default(),
                DateTimeInput { label: "Meeting time", time_label: "Time", value: meeting(), html_name: "meeting",
                    width: Some(320.into()), min: "2024-02-29T14:25", max: "2024-03-02T15:00", has_clear: true,
                    is_loading: is_loading(), on_change: move |next| meeting.set(next),
                }
                output { id: "date-time-input-value", "{display}" }
                button { id: "date-time-input-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            }
            h3 { "DateTimeInput — Validation" }
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Four, width: Some("100%".into()), max_width: Some(400.into()),
                DateTimeInput {
                    label: "Meeting time", value: booked(),
                    on_change: move |next| booked.set(next),
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("This time slot is already booked".into()), message_id: None },
                }
                DateTimeInput {
                    label: "Preferred time", value: preferred(),
                    on_change: move |next| preferred.set(next),
                    status: FieldStatusInput { status_type: InputStatusType::Warning,
                        message: Some("This falls outside business hours".into()), message_id: None },
                }
                DateTimeInput {
                    label: "Start time", value: confirmed(),
                    on_change: move |next| confirmed.set(next),
                    status: FieldStatusInput { status_type: InputStatusType::Success,
                        message: Some("Time confirmed".into()), message_id: None },
                }
            }
            DateTimeInputClosureProbe {}
            DateTimeInputTransitionProbe {}
            h3 { "Native entry-error policies" }
            div { id: "date-time-input-policy-examples",
                DateTimeInputPolicyProbe { id: "policy-default" }
                DateTimeInputPolicyProbe { id: "policy-complete", policy: EntryErrorBehavior::Complete }
                DateTimeInputPolicyProbe { id: "policy-deferred", policy: EntryErrorBehavior::BlurOrEnter }
                FormLayout { default_entry_error_behavior: EntryErrorBehavior::BlurOrEnter,
                    DateTimeInputPolicyProbe { id: "policy-inherited-deferred" }
                    DateTimeInputPolicyProbe { id: "policy-override-complete", policy: EntryErrorBehavior::Complete }
                    FormLayout { default_entry_error_behavior: EntryErrorBehavior::Complete,
                        DateTimeInputPolicyProbe { id: "policy-nearest-complete" }
                    }
                }
                FormLayout { default_entry_error_behavior: EntryErrorBehavior::Complete,
                    DateTimeInputPolicyProbe { id: "policy-inherited-complete" }
                    DateTimeInputPolicyProbe { id: "policy-override-deferred", policy: EntryErrorBehavior::BlurOrEnter }
                }
            }
            h3 { "Native time formats" }
            InternationalizationProvider { locale: "en-US-u-hc-h23",
                div { id: "date-time-input-native-format", style: "max-width:400px",
                    DateTimeInput { label: "Published at", value: "2026-03-10T14:30", is_disabled: true,
                        disabled_message: "Published schedules cannot be edited." }
                    DateTimeInput { label: "Published at (12-hour format)", value: "2026-03-10T14:30",
                        hour_format: TimeInputHourFormat::TwelveHour, is_disabled: true }
                }
            }
            div { id: "date-time-input-status-example",
                DateTimeInput { label: "Review date", time_label: "Review time", value: "2026-04-29T12:00",
                    width: Some(320.into()), description: "Choose an available review slot.",
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("This review slot is already booked.".into()), message_id: Some("review-slot-status".into()) },
                }
            }
        }
    }
}

#[component]
fn DateTimeInputPolicyProbe(
    id: String,
    #[props(default)] policy: Option<EntryErrorBehavior>,
) -> Element {
    let mut value = use_signal(|| Some("2026-03-10T14:30".to_owned()));
    rsx! {
        div { id,
            DateTimeInput {
                label: "Native policy example", value: value(),
                min: "2026-03-10T12:00", max: "2026-03-10T18:00",
                entry_error_behavior: policy,
                on_change: move |next| value.set(next),
            }
            output { {value().unwrap_or_default()} }
        }
    }
}

// The caller explicitly releases work so browser assertions need no timer or service.
#[component]
fn DateTimeInputTransitionProbe() -> Element {
    let mut value = use_signal(|| Some("2026-03-10T14:30:45".to_owned()));
    let mut events = use_signal(Vec::<String>::new);
    let gate = use_hook(|| Rc::new(RefCell::new((false, None::<Waker>))));
    let action_gate = gate.clone();
    let action = Callback::new(
        move |next: Option<String>| -> Pin<Box<dyn Future<Output = ()>>> {
            events
                .write()
                .push(format!("action:{}", next.as_deref().unwrap_or("none")));
            action_gate.borrow_mut().0 = false;
            let gate = action_gate.clone();
            Box::pin(async move {
                poll_fn(move |ctx| {
                    let mut state = gate.borrow_mut();
                    if state.0 {
                        Poll::Ready(())
                    } else {
                        state.1 = Some(ctx.waker().clone());
                        Poll::Pending
                    }
                })
                .await;
                value.set(next);
            })
        },
    );
    let mut constrained = use_signal(|| Some("2026-03-10T14:30".to_owned()));
    rsx! {
        div { id: "date-time-input-transition",
            h3 { "Native caller-owned transition" }
            DateTimeInput { label: "Transition", value: value(), has_seconds: true, has_clear: true,
                html_name: "transition", change_action: action,
                on_change: move |next: Option<String>| events.write().push(format!("change:{}", next.as_deref().unwrap_or("none"))),
            }
            output { id: "date-time-transition-events", {events().join(",")} }
            output { id: "date-time-transition-controlled", {value().unwrap_or_default()} }
            button { id: "date-time-transition-release", r#type: "button", onclick: move |_| {
                let waker = { let mut state = gate.borrow_mut(); state.0 = true; state.1.take() };
                if let Some(waker) = waker { waker.wake(); }
            }, "Complete datetime transition" }
        }
        div { id: "date-time-input-constraints",
            DateTimeInput { label: "Available slot", value: constrained(),
                min: "2026-03-10T12:00", max: "2026-03-12T18:00",
                date_constraints: vec![Callback::new(|date: String| date != "2026-03-11")],
                on_change: move |next| constrained.set(next),
            }
            output { {constrained().unwrap_or_default()} }
        }
    }
}

// Native-only regression fixtures; these do not stand in for the pointer/touch showcase.
#[component]
fn DateTimeInputClosureProbe() -> Element {
    let mut value = use_signal(|| Some("2026-03-10T14:30".to_owned()));
    let mut events = use_signal(Vec::<String>::new);
    let mut is_disabled = use_signal(|| false);
    let mut mounted = use_signal(|| None::<MountedEvent>);
    rsx! {
        div { id: "date-time-input-dom-contract",
            DateTimeInput {
                id: "date-time-contract-date", label: "DOM contract", value: value(),
                is_disabled: is_disabled(), disabled_message: "Contract is locked",
                control_class: "closure-row", control_style: "column-gap:13px",
                described_by: "date-time-contract-description", "aria-label": "Contract date",
                onmounted: move |event| mounted.set(Some(event)),
                on_change: move |next: Option<String>| {
                    events.write().push("change".into()); value.set(next);
                },
                oninput: move |_| events.write().push("input".into()),
                onchange: move |_| events.write().push("dom-change".into()),
                onclick: move |_| events.write().push("click".into()),
                onkeydown: move |_| events.write().push("key".into()),
                onfocus: move |_| events.write().push("focus".into()),
                onblur: move |_| events.write().push("blur".into()),
            }
            span { id: "date-time-contract-description", "Date-only description" }
            output { class: "events", {events().join(",")} }
            output { class: "value", {value().unwrap_or_default()} }
            button { class: "reset", onclick: move |_| events.set(Vec::new()), "Reset events" }
            button { class: "lock", onclick: move |_| is_disabled.toggle(), "Toggle contract lock" }
            button { class: "focus-ref", onclick: move |_| {
                if let Some(node) = mounted() { spawn(async move { let _ = node.set_focus(true).await; }); }
            }, "Focus mounted input" }
        }
        for (id, severity, message) in [
            ("refusal-warning", InputStatusType::Warning, Some("Caller warning")),
            ("refusal-success", InputStatusType::Success, Some("Caller success")),
            ("refusal-error", InputStatusType::Error, Some("Caller error")),
            ("refusal-empty-error", InputStatusType::Error, Some("")),
            ("refusal-bare-error", InputStatusType::Error, None),
        ] {
            div { id,
                DateTimeInput { label: "Native refusal precedence", value: "2026-03-10T14:30",
                    min: "2026-03-10T12:00", max: "2026-03-10T18:00",
                    status: FieldStatusInput { status_type: severity,
                        message: message.map(str::to_owned), message_id: None },
                }
            }
        }
    }
}
