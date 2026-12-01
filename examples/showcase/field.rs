use dioxus::prelude::*;

use astryx_dioxus::{
    Field, FieldStatusInput, FieldStatusPlacement, FormLayout, FormLayoutDirection, HStack, Icon,
    IconSize, InputStatusType, Selector, SelectorChoice, SpacingStep, StackCrossAlignment,
    StackItem, StackItemSize, StackWrap, TextInput, TextInputType,
};

fn status(status_type: InputStatusType, message: &str) -> FieldStatusInput {
    FieldStatusInput {
        status_type,
        message: Some(message.into()),
        message_id: None,
    }
}

const CONTROL: &str = "background:var(--color-background-surface);color:var(--color-text-primary);border:1px solid var(--color-border-emphasized);border-radius:var(--radius-element);padding:4px 8px;min-width:0;font:inherit";
const FIXED_HEIGHT: &str = "box-sizing:border-box;height:var(--size-element-md)";

#[component]
fn OrderFilter(
    label: &'static str,
    options: &'static [&'static str],
    initial: &'static str,
) -> Element {
    let mut selection = use_signal(|| initial.to_owned());
    let options = options
        .iter()
        .map(|&option| SelectorChoice {
            value: option.into(),
            label: option.into(),
            is_disabled: false,
        })
        .collect::<Vec<_>>();
    rsx! {
        div { style: "flex:0 1 auto;inline-size:max-content;min-inline-size:0;max-inline-size:100%",
            Selector { label, is_label_hidden: true, options, value: Some(selection()),
                on_change: move |next| selection.set(next),
            }
        }
    }
}

#[component]
fn OrdersFilterBar() -> Element {
    let mut query = use_signal(String::new);
    rsx! {
        HStack { id: "field-filter-bar", gap: SpacingStep::Two, wrap: StackWrap::Wrap,
            v_align: StackCrossAlignment::Center,
            StackItem { size: StackItemSize::Fill, style: "flex-basis:14rem;min-inline-size:0",
                TextInput { id: "field-filter-query", label: "Search orders", is_label_hidden: true,
                    placeholder: "Search by order or customer", value: query(),
                    on_change: move |next| query.set(next),
                    start_icon: rsx! { Icon { size: IconSize::Small, icon: "search" } },
                }
            }
            OrderFilter { label: "Status", initial: "Awaiting fulfillment",
                options: &["All statuses", "Awaiting fulfillment", "Shipped", "Delivered", "Returned"],
            }
            OrderFilter { label: "Region", initial: "All regions",
                options: &["All regions", "North America", "Europe", "Asia Pacific"],
            }
            OrderFilter { label: "Sort", initial: "Newest first",
                options: &["Newest first", "Oldest first", "Highest total"],
            }
        }
    }
}

#[component]
fn FieldRequired() -> Element {
    let mut username = use_signal(String::new);
    let mut email = use_signal(String::new);
    rsx! {
        HStack { gap: SpacingStep::Four, wrap: StackWrap::Wrap,
            TextInput { id: "field-username", label: "Username", is_required: true,
                style: "flex:1 1 12rem", placeholder: "Enter your username",
                value: username(), on_change: move |next| username.set(next),
            }
            TextInput { id: "field-backup", label: "Backup email", is_optional: true,
                input_type: TextInputType::Email, style: "flex:1 1 12rem", placeholder: "you@example.com",
                value: email(), on_change: move |next| email.set(next),
            }
        }
    }
}

#[component]
fn FieldShowcase() -> Element {
    let mut email = use_signal(String::new);
    let has_error = !email().is_empty() && !email().contains('@');
    rsx! {
        Field { label: "Email", input_id: "field-email", width: Some("320px".into()), style: "max-width:100%",
            description: "We will never share your email.", is_required: true,
            status: has_error.then(|| status(InputStatusType::Error, "Enter a valid email address.")),
            input { id: "field-email", "data-size": "md", style: "{CONTROL};{FIXED_HEIGHT}",
                r#type: "email", placeholder: "you@example.com", required: true,
                "aria-invalid": has_error.then_some("true"),
                "aria-describedby": if has_error { "field-email-desc field-email-status" } else { "field-email-desc" },
                oninput: move |event| email.set(event.value()),
            }
        }
    }
}

#[component]
fn FieldWithDescription() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    rsx! {
        FormLayout { direction: FormLayoutDirection::HorizontalLabels,
            TextInput { id: "field-contact", label: "Email", input_type: TextInputType::Email,
                description: "We'll send a confirmation link to this address", placeholder: "you@example.com",
                value: email(), on_change: move |next| email.set(next),
            }
            TextInput { id: "field-password", label: "Password", input_type: TextInputType::Password,
                description: "At least 8 characters with one uppercase letter", placeholder: "Create a password",
                label_tooltip: "Use a password you do not use for another account.",
                value: password(), on_change: move |next| password.set(next),
            }
        }
    }
}

#[component]
fn FieldStatusVariants() -> Element {
    let mut email = use_signal(|| "bad-email".to_owned());
    let mut username = use_signal(|| "admin".to_owned());
    let mut api_key = use_signal(|| "example-key".to_owned());
    rsx! {
        FormLayout {
            TextInput { id: "field-work-email", label: "Email", input_type: TextInputType::Email,
                description: "Enter your work email", value: email(), on_change: move |next| email.set(next),
                status: status(InputStatusType::Error, "Please enter a valid email address"),
            }
            TextInput { id: "field-handle", label: "Username",
                description: "Choose a unique username", value: username(), on_change: move |next| username.set(next),
                status: status(InputStatusType::Warning, "This username is reserved for administrators"),
            }
            TextInput { id: "field-key", label: "API Key",
                description: "Paste your API key", value: api_key(), on_change: move |next| api_key.set(next),
                status: status(InputStatusType::Success, "API key is valid and active"),
            }
        }
    }
}

#[component]
pub(super) fn FieldExamples() -> Element {
    rsx! {
        section { id: "field-examples", "data-astryx-theme": "neutral",
            h2 { "Field" }
            FieldShowcase {}
            h3 { "Field — Description" }
            FieldWithDescription {}
            h3 { "Field — Required & Optional" }
            FieldRequired {}
            h3 { "Filter bar" }
            OrdersFilterBar {}
            h3 { "Wrap a custom control" }
            Field { label: "Confidence", input_id: "confidence-slider", width: Some("320px".into()), style: "max-width:100%",
                description: "Choose how strict the review should be.", description_id: "confidence-help",
                status_variant: FieldStatusPlacement::Detached,
                status: FieldStatusInput {
                    status_type: InputStatusType::Success,
                    message: Some("Recommended default".into()),
                    message_id: Some("confidence-feedback".into()),
                },
                input { id: "confidence-slider", r#type: "range", min: "0", max: "100", value: "60",
                    "aria-describedby": "confidence-help confidence-feedback",
                }
            }
            h3 { "Field — Validation States" }
            FieldStatusVariants {}
        }
    }
}
