use std::future::Future;
use std::pin::Pin;

use dioxus::document::Eval;
use dioxus::prelude::*;

use astryx_dioxus::{
    AutoCapitalize, EnterKeyHint, FieldStatusInput, FieldStatusPlacement, Icon, IconSize,
    InputMode, InputStatusType, TextArea,
};

#[component]
pub(super) fn TextAreaExamples() -> Element {
    let mut description = use_signal(|| "Initial description".to_owned());
    let mut last_event = use_signal(|| "");
    let mut is_loading = use_signal(|| false);
    let mut textarea = use_signal(|| None::<MountedEvent>);
    rsx! {
        section { id: "text-area-examples",
            h2 { "TextArea" }
            h3 { "Interactive event and form demo" }
            TextArea { id: "description-area", label: "Description", value: description(),
                placeholder: "Enter a description...", width: Some("320px".into()), enter_key_hint: EnterKeyHint::Send,
                autocomplete: "off", has_spell_check: false, is_loading: is_loading(),
                onmounted: move |event| textarea.set(Some(event)),
                onfocus: move |_| last_event.set("Focused"),
                onblur: move |_| last_event.set("Blurred"),
                onpaste: move |_| last_event.set("Paste requested"),
                on_change: move |value| description.set(value),
            }
            button { id: "text-area-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            button { id: "text-area-focus", r#type: "button",
                onclick: move |_| {
                    let mounted = textarea.peek().clone();
                    if let Some(mounted) = mounted {
                        spawn(async move { let _ = mounted.data().set_focus(true).await; });
                    }
                },
                "Focus description"
            }
            output { id: "description-preview", "{description}" }
            p { id: "text-area-last-event", "{last_event}" }
            form { id: "text-area-form",
                TextArea { id: "disabled-area", label: "Disabled field", value: "Unavailable",
                    is_disabled: true, is_read_only: true, html_name: "disabled",
                    disabled_message: "Editing is locked after submission.",
                }
                TextArea { id: "read-only-area", label: "Read-only field", value: "Reference notes", is_read_only: true, html_name: "reference" }
            }
            TextArea { id: "validation-area", label: "Error message (detached)", value: "", description: "Explain the issue.", is_required: true,
                status_variant: FieldStatusPlacement::Detached,
                status: status(InputStatusType::Error, Some("Enter a description.")),
            }
            h3 { "Text Area" }
            TextAreaShowcase {}
            h3 { "TextArea — States" }
            TextAreaStates {}
            h3 { "TextArea — Validation" }
            TextAreaValidation {}
            h3 { "TextArea — Icon" }
            TextAreaWithIcon {}
            TextAreaActionExample {}
            TextAreaKeyboardHintsExample {}
        }
    }
}

#[component]
fn TextAreaKeyboardHintsExample() -> Element {
    let mut value = use_signal(String::new);
    let mut enter_count = use_signal(|| 0_u32);
    rsx! {
        details { id: "text-area-keyboard-example",
            summary { "TextArea — Keyboard hints and caller-owned Return" }
            p { "Numeric requests a keyboard, not validation. This example's own handler counts Return instead of inserting a line break." }
            TextArea { id: "text-area-keyboard", label: "Keyboard hints", value: value(),
                enter_key_hint: EnterKeyHint::Done, input_mode: InputMode::Numeric,
                auto_capitalize: AutoCapitalize::Off,
                autocomplete: "section-notes shipping street-address",
                on_change: move |next| value.set(next),
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Enter {
                        event.prevent_default();
                        enter_count += 1;
                    }
                },
            }
            output { id: "text-area-keyboard-value", "{value}" }
            output { id: "text-area-keyboard-enter-count", "{enter_count}" }
        }
    }
}

#[component]
fn TextAreaActionExample() -> Element {
    let mut requests = use_signal(Vec::<Eval>::new);
    let mut events = use_signal(String::new);
    use_drop(move || {
        if let Ok(requests) = requests.try_peek() {
            for request in requests.iter() {
                let _ = request.send(false);
            }
        }
    });
    rsx! {
        details { id: "text-area-action-example",
            summary { "TextArea — Optimistic edit" }
            p { "Edit the note, then finish the simulated request to return to the saved text." }
            TextArea { id: "text-area-action", label: "Note", value: "Saved note",
                on_change: move |_| events.write().push_str("change;"),
                change_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                    Box::pin(async move {
                        let request = document::eval("await dioxus.recv();");
                        requests.write().push(request);
                        events.write().push_str("action;");
                        let _ = request.await;
                        events.write().push_str("settled;");
                    })
                },
            }
            button { id: "text-area-finish-edit", r#type: "button", disabled: requests.read().is_empty(),
                onclick: move |_| {
                    let mut requests = requests.write();
                    if !requests.is_empty() {
                        let _ = requests.remove(0).send(true);
                    }
                },
                "Finish oldest request"
            }
            output { id: "text-area-action-events", "{events}" }
        }
    }
}

const PATTERN_WIDTH: &str = "width: 400px; max-width: 100%;";
const PATTERN_STACK: &str = "width: 400px; max-width: 100%; display: grid; gap: var(--spacing-4);";

#[component]
fn TextAreaShowcase() -> Element {
    let mut value = use_signal(String::new);
    rsx! {
        div { style: PATTERN_WIDTH,
            TextArea { label: "Description", value: value(), placeholder: "Enter a description...",
                on_change: move |next| value.set(next),
            }
        }
    }
}

#[component]
fn TextAreaStates() -> Element {
    let mut required_value = use_signal(String::new);
    rsx! {
        div { style: PATTERN_STACK,
            TextArea { label: "Required field", value: required_value(), placeholder: "Describe the issue...",
                is_required: true, on_change: move |next| required_value.set(next),
            }
            TextArea { label: "Disabled field", value: "This field is disabled and cannot be edited.",
                is_disabled: true,
            }
            TextArea { label: "Loading field", value: "", placeholder: "Generating summary...", is_loading: true }
        }
    }
}

fn status(status_type: InputStatusType, message: Option<&str>) -> FieldStatusInput {
    FieldStatusInput {
        status_type,
        message: message.map(str::to_owned),
        message_id: None,
    }
}

#[component]
fn TextAreaValidation() -> Element {
    let mut error = use_signal(|| "Fix the".to_owned());
    let mut warning = use_signal(|| "Summarize the Q2 results".to_owned());
    let mut success = use_signal(|| {
        "Redesign the onboarding flow to reduce drop-off by 15% in Q3. Focus on simplifying the account creation step and adding a progress indicator.".to_owned()
    });
    let mut no_message = use_signal(|| "Invalid content".to_owned());
    rsx! {
        div { style: PATTERN_STACK,
            TextArea { label: "Error message", value: error(), on_change: move |next| error.set(next),
                status: status(InputStatusType::Error, Some("Description must be at least 20 characters.")),
            }
            TextArea { label: "Warning message", value: warning(), on_change: move |next| warning.set(next),
                status: status(InputStatusType::Warning, Some("Consider adding more detail for clarity.")),
            }
            TextArea { label: "Success message", value: success(), on_change: move |next| success.set(next),
                status: status(InputStatusType::Success, Some("Looks good — clear and actionable.")),
            }
            TextArea { label: "Error without message", value: no_message(), on_change: move |next| no_message.set(next),
                status: status(InputStatusType::Error, None),
            }
        }
    }
}

#[component]
fn TextAreaWithIcon() -> Element {
    let mut notes = use_signal(String::new);
    rsx! {
        div { style: PATTERN_WIDTH,
            TextArea { label: "Meeting notes", description: "Capture key decisions and action items.",
                value: notes(), placeholder: "What was discussed?", on_change: move |next| notes.set(next),
                start_icon: rsx! {
                    Icon { size: IconSize::Small, icon: rsx! {
                        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                            stroke_linecap: "round", stroke_linejoin: "round",
                            path { d: "m16.86 4.49 2.65 2.65M4 20l4.24-1 11.27-11.86a1.87 1.87 0 0 0-2.65-2.65L5 15.76 4 20Z" }
                            path { d: "M11 5H5a2 2 0 0 0-2 2v12m2 2h12a2 2 0 0 0 2-2v-6" }
                        }
                    } }
                },
            }
        }
    }
}
