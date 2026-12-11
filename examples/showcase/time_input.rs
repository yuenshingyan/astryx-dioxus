use std::cell::RefCell;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Poll, Waker};

use dioxus::prelude::*;

use astryx_dioxus::{
    EntryErrorBehavior, FieldStatusInput, FieldStatusPlacement, FormLayout, InputStatusType,
    InternationalizationProvider, TimeInput, TimeInputEntryError, TimeInputHourFormat,
    TimeInputNativePicker, TimeInputPresentation,
};

#[component]
pub(super) fn TimeInputExamples() -> Element {
    let mut time = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);
    let display = time().unwrap_or_else(|| "No time selected".to_owned());
    let mut adaptive = use_signal(|| None::<String>);
    let mut dinner = use_signal(|| None::<String>);
    let mut twelve = use_signal(|| Some("14:30".to_owned()));
    let mut twenty_four = use_signal(|| Some("14:30".to_owned()));
    let mut precise = use_signal(|| Some("14:30:45".to_owned()));
    let mut slot = use_signal(|| Some("09:00".to_owned()));
    let mut default_time = use_signal(|| None::<String>);
    let mut error = use_signal(|| Some("22:00".to_owned()));
    let mut warning = use_signal(|| Some("07:00".to_owned()));
    let mut success = use_signal(|| Some("10:00".to_owned()));
    rsx! {
        section { id: "time-input-examples",
            h2 { "Time Input" }
            TimeInput { id: "time-input-showcase", label: "Time", value: adaptive(), width: Some(320.into()),
                on_change: move |next| adaptive.set(next),
            }
            output { id: "time-input-showcase-value", {adaptive().unwrap_or_default()} }
            h3 { "TimeInput — Constrained" }
            TimeInput { id: "time-input-constrained", label: "Dinner reservation", min: "17:00", max: "22:00",
                description: "Evening seating: 5 PM – 10 PM", placeholder: "Select reservation time",
                value: dinner(), has_clear: true, on_change: move |next| dinner.set(next),
            }
            output { id: "time-input-constrained-value", {dinner().unwrap_or_default()} }
            h3 { "TimeInput — Formats" }
            p { "Format variations for different contexts" }
            TimeInput { id: "time-input-12-hour", label: "12-hour", value: twelve(), hour_format: TimeInputHourFormat::TwelveHour,
                on_change: move |next| twelve.set(next),
            }
            TimeInput { id: "time-input-24-hour", label: "24-hour", value: twenty_four(), hour_format: TimeInputHourFormat::TwentyFourHour,
                on_change: move |next| twenty_four.set(next),
            }
            output { id: "time-input-12-hour-value", hidden: true, {twelve().unwrap_or_default()} }
            output { id: "time-input-24-hour-value", hidden: true, {twenty_four().unwrap_or_default()} }
            TimeInput { id: "time-input-seconds", label: "With seconds", value: precise(), has_seconds: true,
                on_change: move |next| precise.set(next),
            }
            output { id: "time-input-seconds-value", hidden: true, {precise().unwrap_or_default()} }
            h3 { "TimeInput — Increment" }
            TimeInput { id: "time-input-increment", label: "Appointment slot", increment: 15.0, value: slot(), has_clear: true,
                description: "Use arrow keys to change by 15 minutes", on_change: move |next| slot.set(next),
            }
            output { id: "time-input-increment-value", hidden: true, {slot().unwrap_or_default()} }
            h3 { "TimeInput — States" }
            TimeInput { id: "time-input-default", label: "Default field", value: default_time(), on_change: move |next| default_time.set(next) }
            output { id: "time-input-default-value", hidden: true, {default_time().unwrap_or_default()} }
            TimeInput { id: "time-input-disabled", label: "Disabled field", value: "10:00", is_disabled: true,
                disabled_message: "This time is set by the schedule.",
            }
            TimeInput { id: "time-input-error", label: "Error message", value: error(), on_change: move |next| error.set(next),
                status: feedback(InputStatusType::Error, "Time must be during business hours"),
            }
            output { id: "time-input-error-value", hidden: true, {error().unwrap_or_default()} }
            TimeInput { id: "time-input-warning", label: "Warning message", value: warning(), on_change: move |next| warning.set(next),
                status: feedback(InputStatusType::Warning, "Early morning — are you sure?"),
            }
            output { id: "time-input-warning-value", hidden: true, {warning().unwrap_or_default()} }
            TimeInput { id: "time-input-success", label: "Success message", value: success(), on_change: move |next| success.set(next),
                status: feedback(InputStatusType::Success, "Time slot is available"),
            }
            output { id: "time-input-success-value", hidden: true, {success().unwrap_or_default()} }
            h3 { "Presentation and locale contracts" }
            div { id: "time-input-closure",
                TimeInput { id: "time-closure-text", label: "Typed presentation",
                    presentation: TimeInputPresentation::TextInput, value: "14:30" }
                TimeInput { id: "time-closure-popover", label: "Popover alias",
                    presentation: TimeInputPresentation::Popover, value: "14:30" }
                TimeInput { id: "time-closure-touch", label: "Legacy touch",
                    native_picker: TimeInputNativePicker::Touch, value: "14:30" }
                TimeInput { id: "time-closure-always", label: "Legacy always",
                    native_picker: TimeInputNativePicker::Always, has_seconds: true,
                    increment: 15.0, value: "14:30:45" }
                TimeInput { id: "time-closure-never", label: "Legacy never",
                    native_picker: TimeInputNativePicker::Never, value: "14:30" }
                TimeInput { id: "time-closure-override-text", label: "Explicit typed wins",
                    native_picker: TimeInputNativePicker::Always,
                    presentation: TimeInputPresentation::TextInput, value: "14:30" }
                TimeInput { id: "time-closure-override-native", label: "Explicit native wins",
                    native_picker: TimeInputNativePicker::Never,
                    presentation: TimeInputPresentation::Native, has_seconds: true,
                    increment: 15.0, value: "14:30:45" }
                InternationalizationProvider { locale: "en-GB-u-hc-h12",
                    TimeInput { id: "time-closure-prefer-12", label: "Provider prefers twelve",
                        value: "14:30" }
                    TimeInput { id: "time-closure-fixed-24", label: "Fixed twenty-four",
                        value: "14:30", hour_format: TimeInputHourFormat::TwentyFourHour }
                }
                InternationalizationProvider { locale: "en-US-u-hc-h23",
                    TimeInput { id: "time-closure-prefer-24", label: "Provider prefers twenty-four",
                        value: "14:30" }
                    TimeInput { id: "time-closure-fixed-12", label: "Fixed twelve",
                        value: "14:30", hour_format: TimeInputHourFormat::TwelveHour }
                }
            }
            TimeInputStepProbe { id: "time-step-default" }
            TimeInputStepProbe { id: "time-step-fractional", increment: 1.5 }
            TimeInputTransitionProbe {}
            h3 { "Entry error contracts" }
            TimeInputBaseProbe {}
            for (name, severity) in [("error", InputStatusType::Error), ("warning", InputStatusType::Warning), ("success", InputStatusType::Success)] {
                TimeInputEntryProbe { id: "time-error-caller-{name}", caller_status: severity }
                TimeInputEntryProbe { id: "time-error-caller-native-{name}", caller_status: severity, is_native: true }
            }
            TimeInputEntryProbe { id: "time-error-fallback" }
            TimeInputEntryProbe { id: "time-error-announcement", policy: EntryErrorBehavior::BlurOrEnter }
            FormLayout { default_entry_error_behavior: EntryErrorBehavior::Complete,
                FormLayout { default_entry_error_behavior: EntryErrorBehavior::BlurOrEnter,
                    TimeInputEntryProbe { id: "time-error-inherited" }
                    TimeInputEntryProbe { id: "time-error-own-complete", policy: EntryErrorBehavior::Complete }
                }
                TimeInputEntryProbe { id: "time-error-deferred", policy: EntryErrorBehavior::BlurOrEnter }
            }
            TimeInputEntryProbe { id: "time-error-twelve", is_twelve_hour: true }
            TimeInputEntryProbe { id: "time-error-native", is_native: true,
                policy: EntryErrorBehavior::BlurOrEnter }
            h3 { "Native time in a form" }
            form { onsubmit: move |event| event.prevent_default(),
                TimeInput { label: "Time", value: time(), html_name: "time", width: Some(320.into()),
                    presentation: TimeInputPresentation::Native,
                    min: "09:00", max: "17:00", has_clear: true, is_loading: is_loading(), description: "Choose a time from 09:00 to 17:00.",
                    on_change: move |value| time.set(value),
                }
                output { id: "time-input-value", "{display}" }
                button { id: "time-input-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
                TimeInput { label: "Time with seconds", value: "12:34:56", has_seconds: true, html_name: "precise",
                    presentation: TimeInputPresentation::Native,
                }
                TimeInput { label: "Unavailable time", value: "12:00", is_disabled: true, has_clear: true, html_name: "unavailable",
                    presentation: TimeInputPresentation::Native,
                }
            }
            div { id: "time-input-status-example",
                TimeInput { label: "Review time", value: "12:00", width: Some(320.into()),
                    description: "Choose a time outside the lunch break.", status_variant: FieldStatusPlacement::Detached,
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("This time overlaps the lunch break.".into()), message_id: None },
                }
            }
        }
    }
}

#[component]
fn TimeInputStepProbe(id: String, #[props(default = 1.0)] increment: f64) -> Element {
    let mut value = use_signal(|| Some("09:00".to_owned()));
    rsx! {
        TimeInput { id, label: "Step contract", value: value(), increment,
            presentation: TimeInputPresentation::TextInput,
            min: "09:00", max: "09:01", hour_format: TimeInputHourFormat::TwentyFourHour,
            on_change: move |next| value.set(next),
        }
    }
}

// Caller-owned gate makes pending behavior reproducible without timers.
#[component]
fn TimeInputTransitionProbe() -> Element {
    let mut value = use_signal(|| Some("14:30:45".to_owned()));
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
    rsx! {
        div { id: "time-transition",
            TimeInput { id: "time-transition-input", label: "Transition", value: value(),
                presentation: TimeInputPresentation::TextInput,
                hour_format: TimeInputHourFormat::TwentyFourHour,
                has_seconds: true, has_clear: true, change_action: action,
                on_change: move |next: Option<String>| events.write().push(format!("change:{}", next.as_deref().unwrap_or("none"))),
            }
            output { id: "time-transition-events", {events().join(",")} }
            output { id: "time-transition-controlled", {value().unwrap_or_default()} }
            button { id: "time-transition-release", r#type: "button", onclick: move |_| {
                let waker = { let mut state = gate.borrow_mut(); state.0 = true; state.1.take() };
                if let Some(waker) = waker { waker.wake(); }
            }, "Complete time transition" }
        }
    }
}

#[component]
fn TimeInputEntryProbe(
    id: String,
    #[props(default)] policy: Option<EntryErrorBehavior>,
    #[props(default)] is_twelve_hour: bool,
    #[props(default)] is_native: bool,
    #[props(default)] caller_status: Option<InputStatusType>,
) -> Element {
    let mut value = use_signal(|| Some("10:00".to_owned()));
    let mut events = use_signal(Vec::<String>::new);
    let mut is_relaxed = use_signal(|| false);
    let mut is_disabled = use_signal(|| false);
    let mut is_mounted = use_signal(|| true);
    rsx! {
        div { id: "{id}-probe",
            if is_mounted() {
                TimeInput { id: id.clone(), label: "Entry contract", value: value(),
                    min: if is_relaxed() { "00:00" } else { "09:00" }, max: "17:00",
                    presentation: if is_native { TimeInputPresentation::Native } else { TimeInputPresentation::TextInput },
                    hour_format: if is_twelve_hour { TimeInputHourFormat::TwelveHour } else { TimeInputHourFormat::TwentyFourHour },
                    entry_error_behavior: policy, is_disabled: is_disabled(),
                    status: caller_status.map(|severity| feedback(severity, "Caller feedback")),
                    on_change: move |next| value.set(next),
                    on_entry_error_change: move |next: Option<TimeInputEntryError>| {
                        events.write().push(match next {
                            Some(error) => format!("{:?}|{}|{}", error.kind, error.text, error.value.as_deref().unwrap_or("none")),
                            None => "null".to_owned(),
                        });
                    },
                }
            }
            output { id: "{id}-events", {events().join("\n")} }
            output { id: "{id}-value", {value().unwrap_or_default()} }
            button { id: "{id}-bounds", r#type: "button", onclick: move |_| is_relaxed.toggle(), "Toggle bounds" }
            button { id: "{id}-disable", r#type: "button", onclick: move |_| is_disabled.toggle(), "Toggle disabled" }
            button { id: "{id}-replace", r#type: "button", onclick: move |_| value.set(Some("11:00".to_owned())), "Replace value" }
            button { id: "{id}-mount", r#type: "button", onclick: move |_| is_mounted.toggle(), "Toggle mounted" }
        }
    }
}

#[component]
fn TimeInputBaseProbe() -> Element {
    let mut value = use_signal(|| None::<String>);
    let mut events = use_signal(Vec::<String>::new);
    let mut mounted = use_signal(|| None::<MountedEvent>);
    rsx! {
        div { id: "time-base-probe",
            span { id: "time-base-extra", "Additional time help" }
            TimeInput { id: "time-base", label: "Base contract", description: "Local clock",
                label_tooltip: "Use your local time", value: value(),
                hour_format: TimeInputHourFormat::TwentyFourHour,
                "aria-describedby": "time-base-extra", "data-probe": "semantic-control",
                onmounted: move |event| mounted.set(Some(event)),
                on_change: move |next: Option<String>| {
                    events.write().push(format!("change:{}", next.as_deref().unwrap_or("none")));
                    value.set(next);
                },
                oninput: move |event: FormEvent| {
                    events.write().push("input".to_owned());
                    event.prevent_default();
                },
                onchange: move |event: FormEvent| {
                    events.write().push("dom-change".to_owned());
                    event.prevent_default();
                },
                onkeydown: move |event: KeyboardEvent| {
                    events.write().push("key".to_owned());
                    event.prevent_default();
                },
                onfocus: move |_| events.write().push("focus".to_owned()),
                onblur: move |_| events.write().push("blur".to_owned()),
                onclick: move |_| events.write().push("click".to_owned()),
            }
            output { id: "time-base-events", {events().join(",")} }
            button { id: "time-base-focus", r#type: "button", onclick: move |_| {
                if let Some(event) = mounted() {
                    spawn(async move { let _ = event.data().set_focus(true).await; });
                }
            }, "Focus mounted input" }
        }
    }
}

fn feedback(status_type: InputStatusType, message: &str) -> FieldStatusInput {
    FieldStatusInput {
        status_type,
        message: Some(message.to_owned()),
        message_id: None,
    }
}
