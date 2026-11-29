use dioxus::prelude::*;

use astryx_dioxus::{
    Field, FieldStatusInput, FieldStatusPlacement, FormLayout, FormLayoutDirection, HStack, Icon,
    IconSize, InputStatusType, Selector, SelectorChoice, SpacingStep, StackCrossAlignment,
    StackItem, StackItemSize, StackWrap, TextInput,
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
                TextInput { label: "Search orders", is_label_hidden: true,
                    placeholder: "Search by order or customer", value: query(),
                    on_change: move |next| query.set(next),
                    start_icon: rsx! {
                        Icon { size: IconSize::Small, icon: rsx! {
                            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
                                stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
                                path { d: "m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.197 5.197a7.5 7.5 0 0 0 10.606 10.606Z" }
                            }
                        } }
                    },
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
                style: "flex:1 1 12rem", placeholder: "you@example.com",
                value: email(), on_change: move |next| email.set(next),
            }
        }
    }
}

#[component]
pub(super) fn FieldExamples() -> Element {
    let mut email = use_signal(String::new);
    let has_error = !email().is_empty() && !email().contains('@');
    rsx! {
        section { id: "field-examples", "data-astryx-theme": "neutral",
            h2 { "Field" }
            h3 { "Showcase" }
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
            h3 { "With description" }
            FormLayout { direction: FormLayoutDirection::HorizontalLabels,
                Field { label: "Email", input_id: "field-contact", description: "We'll send a confirmation link to this address",
                    input { id: "field-contact", style: CONTROL, "aria-describedby": "field-contact-desc", placeholder: "you@example.com" }
                }
                Field { label: "Password", input_id: "field-password", description: "At least 8 characters with one uppercase letter",
                    label_tooltip: "Use a password you do not use for another account.", label_tooltip_name: "About password requirements",
                    input { id: "field-password", style: CONTROL, r#type: "password", "aria-describedby": "field-password-desc", placeholder: "Create a password" }
                }
            }
            h3 { "Field — Required & Optional" }
            FieldRequired {}
            h3 { "Filter bar" }
            OrdersFilterBar {}
            h3 { "Wrap a custom control" }
            Field { label: "Volume", input_id: "field-volume", width: Some("320px".into()), style: "max-width:100%",
                description: "Adjust the playback volume.", description_id: "field-volume-help",
                status_variant: FieldStatusPlacement::Detached,
                status: FieldStatusInput {
                    status_type: InputStatusType::Success,
                    message: Some("Volume can be adjusted.".into()),
                    message_id: Some("field-volume-feedback".into()),
                },
                input { id: "field-volume", r#type: "range", min: "0", max: "100",
                    "aria-describedby": "field-volume-help field-volume-feedback",
                }
            }
            h3 { "Status variants" }
            FormLayout {
                for (id, label, description, severity, message, placement) in [
                    ("field-work-email", "Email", "Enter your work email", InputStatusType::Error, "This email address is already in use", FieldStatusPlacement::Attached),
                    ("field-handle", "Username", "Choose a unique username", InputStatusType::Warning, "This username is similar to an existing one", FieldStatusPlacement::Detached),
                    ("field-key", "API Key", "Paste your API key", InputStatusType::Success, "API key is valid and active", FieldStatusPlacement::Attached),
                ] {
                    Field { key: "{id}", label, input_id: id, description, status: status(severity, message), status_variant: placement,
                        input { id, "data-size": "md", style: "{CONTROL};{FIXED_HEIGHT}",
                            "aria-invalid": (severity == InputStatusType::Error).then_some("true"),
                            "aria-describedby": "{id}-desc {id}-status",
                        }
                    }
                }
            }
        }
    }
}
