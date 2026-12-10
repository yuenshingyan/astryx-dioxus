use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, CheckboxIndicatorState, CheckboxList, CheckboxListItem, FieldStatusInput,
    InputStatusType, ListDensity,
};

#[component]
pub(super) fn CheckboxListExamples() -> Element {
    let mut preferences = use_signal(|| vec!["email".to_owned()]);
    let mut disabled_requests = use_signal(|| 0);
    rsx! {
        section { id: "checkbox-list-examples",
            h2 { "CheckboxList" }
            CheckboxList { id: "notification-preferences", label: "Notification preferences",
                description: "Choose how you would like to be notified", has_dividers: true,
                value: preferences(), on_change: move |next| preferences.set(next),
                CheckboxListItem { label: "Email", value: "email", description: Some("Weekly digest every Monday".into()) }
                CheckboxListItem { label: "Push notification", value: "push", description: Some("Instant alerts on your device".into()) }
                CheckboxListItem { label: "SMS", value: "sms", description: Some("Standard messaging rates apply".into()) }
            }
            h3 { "CheckboxList — Select All With Indeterminate" }
            SelectAllExample {}
            h3 { "CheckboxList — With End Content" }
            EndContentExample {}
            h3 { "Required, disabled, and read-only groups" }
            RequiredGroupExample {}
            StandaloneRequiredClosureExample {}
            h3 { "CheckboxListItem states" }
            CheckboxList { label: "Access options", id: "checkbox-list-item-states",
                CheckboxListItem { label: rsx! { strong { "Team access" } }, description: Some("Some teams have access".into()),
                    is_checked: CheckboxIndicatorState::Indeterminate, end_content: rsx! { Badge { label: "Partial" } },
                }
                CheckboxListItem { label: "Guest access", description: Some("Managed by your administrator".into()),
                    is_checked: CheckboxIndicatorState::Checked, is_disabled: true,
                    on_check: move |_| disabled_requests += 1,
                }
                CheckboxListItem { label: rsx! { span { "Pro plan " Badge { label: "Recommended" } } },
                    "aria-label": "Pro plan Recommended option",
                }
            }
            p { id: "checkbox-list-disabled-requests", "Guest access change requests: {disabled_requests}" }
        }
    }
}

const DOCUMENTS: [(&str, &str); 4] = [
    ("transactions", "Transaction history"),
    ("statements", "Account statements"),
    ("tax", "Tax documents"),
    ("invoices", "Invoices"),
];

#[component]
fn SelectAllExample() -> Element {
    let mut selected = use_signal(|| vec!["transactions"]);
    let bulk_state = match selected.read().len() {
        0 => CheckboxIndicatorState::Unchecked,
        len if len == DOCUMENTS.len() => CheckboxIndicatorState::Checked,
        _ => CheckboxIndicatorState::Indeterminate,
    };
    rsx! {
        CheckboxList { id: "checkbox-list-select-all", label: "Include in export", has_dividers: true,
            CheckboxListItem { label: "Select all", is_checked: bulk_state,
                on_check: move |checked| selected.set(if checked { DOCUMENTS.map(|(id, _)| id).to_vec() } else { Vec::new() }),
            }
            for (id, label) in DOCUMENTS {
                CheckboxListItem { key: "{id}", label,
                    is_checked: if selected.read().contains(&id) { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                    on_check: move |checked| {
                        if checked { selected.write().push(id); }
                        else { selected.write().retain(|value| *value != id); }
                    },
                }
            }
        }
    }
}

#[component]
fn EndContentExample() -> Element {
    let mut selected = use_signal(|| vec!["free".to_owned()]);
    rsx! {
        CheckboxList { id: "checkbox-list-add-ons", label: "Add-on packages", has_dividers: true,
            value: selected(), on_change: move |next| selected.set(next),
            CheckboxListItem { label: "Free tier", value: "free", description: Some("Basic features included".into()),
                end_content: rsx! { Badge { variant: BadgeVariant::SUCCESS, label: "$0/mo" } },
            }
            CheckboxListItem { label: "Pro tier", value: "pro", description: Some("Advanced analytics and integrations".into()),
                end_content: rsx! { Badge { variant: BadgeVariant::INFO, label: "$9/mo" } },
            }
            CheckboxListItem { label: "Enterprise", value: "enterprise", description: Some("Custom solutions and dedicated support".into()),
                end_content: rsx! { Badge { variant: BadgeVariant::PURPLE, label: "Custom" } },
            }
        }
    }
}

#[component]
fn StandaloneRequiredClosureExample() -> Element {
    let mut is_checked = use_signal(|| false);
    let mut is_optional = use_signal(|| false);
    let mut submissions = use_signal(|| 0);
    rsx! {
        form { id: "checkbox-list-closure-form",
            onsubmit: move |event| { event.prevent_default(); submissions += 1; },
            CheckboxList { id: "checkbox-list-closure-standalone", label: "Standalone required channels",
                is_required: true, is_optional: is_optional(),
                CheckboxListItem { label: "Read-only channel", is_read_only: true }
                CheckboxListItem { label: "Disabled channel", is_disabled: true }
                CheckboxListItem { label: "Editable channel",
                    is_checked: if is_checked() { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked },
                    on_check: move |checked| is_checked.set(checked),
                }
            }
            button { r#type: "submit", "Submit standalone channels" }
            button { id: "checkbox-list-closure-optionality", r#type: "button",
                onclick: move |_| is_optional.toggle(), "Toggle optional group" }
            output { id: "checkbox-list-closure-submissions", "{submissions}" }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum GroupMode {
    Editable,
    Disabled,
    ReadOnly,
}

#[component]
fn RequiredGroupExample() -> Element {
    let mut selected = use_signal(Vec::<String>::new);
    let mut submissions = use_signal(|| 0);
    let mut mode = use_signal(|| GroupMode::Editable);
    let mut is_reversed = use_signal(|| false);
    let mut options = [("csv", "CSV"), ("pdf", "PDF")];
    if is_reversed() {
        options.reverse();
    }
    rsx! {
        form { id: "checkbox-list-required-form",
            onsubmit: move |event| { event.prevent_default(); submissions += 1; },
            CheckboxList { id: "checkbox-list-required", label: "Export formats", density: ListDensity::Compact,
                is_required: true, is_disabled: mode() == GroupMode::Disabled, is_read_only: mode() == GroupMode::ReadOnly,
                disabled_message: "Export settings are managed by your administrator.",
                value: selected(), on_change: move |next| selected.set(next),
                status: selected.read().is_empty().then(|| FieldStatusInput {
                    status_type: InputStatusType::Error, message: Some("Select at least one format.".into()), message_id: None,
                }),
                CheckboxListItem { label: "Excel", value: "excel", is_disabled: true }
                for (value, label) in options {
                    CheckboxListItem { key: "{value}", value, label, description: Some("Available export format".into()) }
                }
            }
            button { r#type: "submit", "Submit export" }
            button { id: "checkbox-list-reverse", r#type: "button", onclick: move |_| is_reversed.toggle(), "Reverse editable options" }
            button { id: "checkbox-list-disable", r#type: "button", onclick: move |_| mode.set(GroupMode::Disabled), "Disable export options" }
            button { id: "checkbox-list-read-only", r#type: "button", onclick: move |_| mode.set(GroupMode::ReadOnly), "Make export options read-only" }
            button { id: "checkbox-list-edit", r#type: "button", onclick: move |_| mode.set(GroupMode::Editable), "Edit export options" }
            output { id: "checkbox-list-submissions", "{submissions}" }
        }
    }
}
