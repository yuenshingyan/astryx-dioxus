use std::cell::RefCell;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Poll, Waker};

use dioxus::prelude::*;

use astryx_dioxus::{
    DateInput, DateInputEntryError, DateInputFormat, DateInputPresentation, EntryErrorBehavior,
    FieldStatusInput, FieldStatusPlacement, FormLayout, InputStatusType,
};

#[component]
pub(super) fn DateInputExamples() -> Element {
    let mut date = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);
    let display = date().unwrap_or_else(|| "No date selected".to_owned());
    let mut start = use_signal(|| None::<String>);
    let mut event_date = use_signal(|| Some("2026-04-06".to_owned()));
    let mut booking = use_signal(|| None::<String>);
    let mut subscription = use_signal(|| None::<String>);
    let mut formatted = use_signal(|| Some("2026-03-21".to_owned()));
    let mut validation =
        use_signal(|| ["2026-01-25", "2026-12-25", "2026-03-10"].map(|date| Some(date.to_owned())));
    let custom = use_callback(|iso: String| format!("Ship by {iso}"));
    let readable_custom = use_callback(|iso: String| iso.replace('-', "/"));
    let selected = event_date().map_or_else(
        || "No date selected".to_owned(),
        |date| format!("Selected: {date}"),
    );
    let booked = booking().map_or_else(
        || "Pick a date in the available range".to_owned(),
        |date| format!("Booked: {date}"),
    );
    rsx! {
        section { id: "date-input-examples",
            h2 { "Date Input" }
            div {
                DateInput { id: "date-input-start", label: "Start date", placeholder: "Select a date",
                    has_clear: true, width: Some(320.into()), value: start(), on_change: move |value| start.set(value) }
            }
            div {
                h3 { "Clearable" }
                output { "{selected}" }
                DateInput { label: "Event date", description: "Pick a date for your event", has_clear: true,
                    width: Some(320.into()), value: event_date(), on_change: move |value| event_date.set(value) }
            }
            div {
                h3 { "Min/Max Constraints" }
                output { id: "date-input-booked", "{booked}" }
                DateInput { id: "date-input-booking", label: "Booking date", description: "Available dates: February 10 – 25, 2028",
                    placeholder: "Select a booking date", min: "2028-02-10", max: "2028-02-25",
                    presentation: DateInputPresentation::AdaptiveBottomSheet, width: Some(320.into()),
                    value: booking(), on_change: move |value| booking.set(value) }
            }
            div {
                h3 { "Formats" }
                p { "The same committed date, displayed with different formats." }
                for (label, format) in [
                    ("Short month (date)", DateInputFormat::Date),
                    ("Long month (date_long, default)", DateInputFormat::DateLong),
                    ("With weekday (date_weekday)", DateInputFormat::DateWeekday),
                    ("ISO 8601 (system_date)", DateInputFormat::SystemDate),
                    ("Custom function", DateInputFormat::Custom(custom)),
                ] {
                    DateInput { key: "{label}", label, format, width: Some(320.into()),
                        presentation: DateInputPresentation::Popover,
                        value: formatted(), on_change: move |value| formatted.set(value) }
                }
            }
            div {
                h3 { "Readable custom format" }
                DateInput { id: "date-input-readable-custom", label: "Readable custom date",
                    description: "Custom output must be readable as a date to recommit it.",
                    format: DateInputFormat::Custom(readable_custom),
                    presentation: DateInputPresentation::Popover, width: Some(320.into()),
                    value: formatted(), on_change: move |value| formatted.set(value) }
            }
            div {
                h3 { "Description" }
                p { "Helper text explains what the field expects" }
                DateInput { label: "Start date", description: "Your subscription begins on this date", placeholder: "Select a start date",
                    width: Some(320.into()), value: subscription(), on_change: move |value| subscription.set(value) }
            }
            div {
                h3 { "Validation" }
                for (index, (label, status_type, message)) in [
                    ("Event date", InputStatusType::Error, "This date is already booked"),
                    ("Preferred date", InputStatusType::Warning, "This date falls on a holiday"),
                    ("Start date", InputStatusType::Success, "Date confirmed"),
                ].into_iter().enumerate() {
                    DateInput { key: "{index}", label, width: Some(320.into()), value: validation()[index].clone(),
                        status: FieldStatusInput { status_type, message: Some(message.to_owned()), message_id: None },
                        on_change: move |value| validation.write()[index] = value }
                }
            }
            div { id: "date-input-policy-examples",
                h3 { "Entry error timing" }
                DateInputPolicyExample { id: "date-policy-default" }
                DateInputPolicyExample { id: "date-policy-complete", behavior: EntryErrorBehavior::Complete }
                DateInputPolicyExample { id: "date-policy-deferred", behavior: EntryErrorBehavior::BlurOrEnter }
                FormLayout { default_entry_error_behavior: EntryErrorBehavior::BlurOrEnter,
                    DateInputPolicyExample { id: "date-policy-inherited" }
                    DateInputPolicyExample { id: "date-policy-override", behavior: EntryErrorBehavior::Complete }
                    FormLayout { default_entry_error_behavior: EntryErrorBehavior::Complete,
                        DateInputPolicyExample { id: "date-policy-nearest" }
                        DateInputPolicyExample { id: "date-policy-override-deferred", behavior: EntryErrorBehavior::BlurOrEnter }
                    }
                }
            }
            DateInputClosureExample {}
            DateInputClosure13Example {}
            h3 { "Native date field" }
            form { onsubmit: move |event| event.prevent_default(),
                DateInput { label: "Start date", value: date(), html_name: "start", width: Some(320.into()),
                    min: "2024-01-01", max: "2024-12-31", is_required: true, has_clear: true, is_loading: is_loading(),
                    presentation: DateInputPresentation::Native,
                    description: "Choose a date in 2024.", on_change: move |value| date.set(value),
                }
                output { id: "date-input-value", "{display}" }
                button { id: "date-input-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
                DateInput { label: "Unavailable date", value: "2024-03-01", is_disabled: true,
                    disabled_message: "You do not have permission to change this date.",
                    presentation: DateInputPresentation::Native, has_clear: true, html_name: "unavailable" }
            }
            div { id: "date-input-status-example",
                DateInput { label: "Review date", value: "2024-10-12", width: Some(320.into()),
                    description: "Choose a working day.", status_variant: FieldStatusPlacement::Detached,
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("This date falls on a weekend.".into()), message_id: None },
                }
            }
        }
    }
}

#[component]
fn DateInputPolicyExample(id: String, behavior: Option<EntryErrorBehavior>) -> Element {
    let mut value = use_signal(|| None::<String>);
    let mut rejection = use_signal(|| "none".to_owned());
    rsx! {
        DateInput { id: id.clone(), label: id.clone(),
            presentation: DateInputPresentation::Popover, entry_error_behavior: behavior,
            value: value(), on_change: move |next| value.set(next),
            on_entry_error_change: move |error: Option<DateInputEntryError>| rejection.set(error.map_or_else(
                || "none".to_owned(), |error| format!("{:?}:{}", error.kind, error.text))) }
        output { id: "{id}-report", "{rejection}" }
        output { id: "{id}-value", "{value().unwrap_or_default()}" }
    }
}

// Completion stays caller-owned and deterministic: no timer or network service.
#[component]
fn DateInputClosureExample() -> Element {
    let mut value = use_signal(|| Some("2028-02-12".to_owned()));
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
    let mut rejection = use_signal(|| "none".to_owned());
    let mut reports = use_signal(|| 0);
    let mut is_picker_only = use_signal(|| false);
    let mut is_disabled = use_signal(|| false);
    rsx! {
        div { id: "date-input-closure-09",
            h3 { "Caller-owned date transition and rejection details" }
            DateInput { id: "date-closure-action", label: "Transition date", has_clear: true,
                presentation: DateInputPresentation::Popover, value: value(), change_action: action,
                on_change: move |next: Option<String>| events.write().push(format!("change:{}", next.as_deref().unwrap_or("none"))) }
            output { id: "date-closure-events", {events().join(",")} }
            output { id: "date-closure-controlled", "{value().unwrap_or_default()}" }
            button { id: "date-closure-release", r#type: "button", onclick: move |_| {
                let waker = { let mut state = gate.borrow_mut(); state.0 = true; state.1.take() };
                if let Some(waker) = waker { waker.wake(); }
            }, "Complete date transition" }
            DateInput { id: "date-closure-errors", label: "Constrained date",
                presentation: if is_picker_only() { DateInputPresentation::BottomSheet } else { DateInputPresentation::Popover },
                min: "2028-02-10", max: "2028-02-25",
                date_constraints: vec![Callback::new(|date: String| date != "2028-02-20")],
                on_entry_error_change: move |error: Option<DateInputEntryError>| {
                    reports += 1;
                    rejection.set(error.map_or_else(|| "none".to_owned(), |error| format!("{:?}|{}|{}", error.kind, error.text, error.date.unwrap_or_default())));
                } }
            output { id: "date-closure-rejection", "{rejection}" }
            output { id: "date-closure-reports", "{reports}" }
            button { id: "date-closure-surface", r#type: "button", onclick: move |_| is_picker_only.toggle(), "Toggle typed surface" }
            DateInput { id: "date-closure-disabled", label: "Locked date", value: "2028-02-12",
                presentation: DateInputPresentation::Popover, is_disabled: is_disabled(), has_clear: true,
                disabled_message: "Date changes are locked for this example." }
            button { id: "date-closure-lock", r#type: "button", onclick: move |_| is_disabled.toggle(), "Toggle disabled date" }
            for (id, behavior) in [("date-native-complete", EntryErrorBehavior::Complete), ("date-native-deferred", EntryErrorBehavior::BlurOrEnter)] {
                DateInput { id, label: id, presentation: DateInputPresentation::Native,
                    value: "2028-02-12", min: "2028-02-10", max: "2028-02-25", entry_error_behavior: behavior }
            }
        }
    }
}

#[component]
fn DateInputClosure13Example() -> Element {
    rsx! {
        div { id: "date-input-closure-13",
            h3 { "Rejection precedence and input event composition" }
            for (id, severity, has_callback, message) in [
                ("date13-warning", InputStatusType::Warning, true, "Caller warning"),
                ("date13-success", InputStatusType::Success, true, "Caller success"),
                ("date13-error-own", InputStatusType::Error, false, "Caller error without callback"),
                ("date13-error-caller", InputStatusType::Error, true, "Caller rejection wording"),
                ("date13-error-empty", InputStatusType::Error, true, ""),
            ] {
                DateInput { id, label: id, presentation: DateInputPresentation::Popover,
                    status: FieldStatusInput { status_type: severity, message: Some(message.into()), message_id: None },
                    on_entry_error_change: has_callback.then(|| EventHandler::new(|_: Option<DateInputEntryError>| {})) }
            }
            for (id, severity, message) in [
                ("date13-native-warning", InputStatusType::Warning, "Native caller warning"),
                ("date13-native-caller", InputStatusType::Error, "Native caller rejection wording"),
            ] {
                DateInput { id, label: id, presentation: DateInputPresentation::Native,
                    value: "2028-02-12", min: "2028-02-10", max: "2028-02-25",
                    status: FieldStatusInput { status_type: severity, message: Some(message.into()), message_id: None },
                    on_entry_error_change: |_: Option<DateInputEntryError>| {} }
            }
            DateInputClosure13Events { id: "date13-events", presentation: DateInputPresentation::Popover }
            DateInputClosure13Events { id: "date13-native-events", presentation: DateInputPresentation::Native }
            DateInput { id: "date13-native-constraint", label: "Native policy with predicate",
                presentation: DateInputPresentation::Native,
                date_constraints: vec![Callback::new(|_: String| true)] }
        }
    }
}

#[component]
fn DateInputClosure13Events(id: String, presentation: DateInputPresentation) -> Element {
    let mut events = use_signal(Vec::<String>::new);
    let mut value = use_signal(|| None::<String>);
    let mut is_mounted = use_signal(|| false);
    rsx! {
        DateInput { id: id.clone(), label: id.clone(), presentation,
            "aria-label": "Semantic date input", "data-closure-target": "input",
            value: value(), format: DateInputFormat::SystemDate,
            onmounted: move |_| is_mounted.set(true),
            on_change: move |next: Option<String>| {
                events.write().push(format!("change:{}", next.as_deref().unwrap_or("none")));
                value.set(next);
            },
            on_entry_error_change: move |error: Option<DateInputEntryError>| {
                events.write().push(if error.is_some() { "rejection" } else { "accepted" }.into());
            },
            oninput: move |event: FormEvent| { events.write().push("input".into()); event.prevent_default(); },
            onchange: move |event: FormEvent| { events.write().push("dom-change".into()); event.prevent_default(); },
            onblur: move |_| events.write().push("blur".into()),
            onfocus: move |_| events.write().push("focus".into()),
            onclick: move |event: MouseEvent| { events.write().push("click".into()); event.prevent_default(); },
            onkeydown: move |event: KeyboardEvent| { events.write().push(format!("key:{}", event.key())); event.prevent_default(); } }
        output { id: "{id}-events", {events().join(",")} }
        output { id: "{id}-value", "{value().unwrap_or_default()}" }
        output { id: "{id}-mounted", "{is_mounted}" }
        button { id: "{id}-reset", r#type: "button", onclick: move |_| events.write().clear(), "Reset event log" }
    }
}
