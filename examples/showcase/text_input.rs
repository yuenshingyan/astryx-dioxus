use std::future::Future;
use std::pin::Pin;

use dioxus::document::Eval;
use dioxus::prelude::*;

use astryx_dioxus::{
    ElementSize, FieldStatusInput, FieldStatusPlacement, HStack, Icon, IconSize, InputStatusType,
    SpacingStep, Stack, StackDirection, StackWrap, Text, TextInput, TextInputType, TextType,
};

#[component]
pub(super) fn TextInputExamples() -> Element {
    let mut name = use_signal(String::new);
    let mut search = use_signal(String::new);
    let mut filter = use_signal(|| "design systems".to_owned());
    let mut loading_filter = use_signal(|| "Design systems".to_owned());
    let mut is_loading = use_signal(|| false);
    let mut password = use_signal(|| "hunter42".to_owned());
    let mut email = use_signal(|| "sarah@example.com".to_owned());
    let mut described = use_signal(String::new);
    let mut api_key = use_signal(String::new);
    let mut required = use_signal(String::new);
    let mut optional = use_signal(String::new);
    rsx! {
        section { id: "text-input-examples",
            h2 { "TextInput" }
            h3 { "Text Input" }
            TextInput { id: "name-input", label: "Name", value: name(), placeholder: "Enter your name", width: Some("300px".into()), on_change: move |value| name.set(value) }
            output { id: "name-input-preview", "{name}" }
            h3 { "Validation tooltip" }
            TextInput { id: "email-input", label: "Email field", value: "example", input_type: TextInputType::Email, description: "Use a work email.",
                status: status(InputStatusType::Error, Some("Enter a valid email address.")),
                has_status_tooltip: true,
            }
            h3 { "TextInput — Types" }
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three, width: Some("300px".into()), max_width: Some("100%".into()),
                TextInput { label: "Default field", value: described(), on_change: move |value| described.set(value),
                    placeholder: "Enter your email", description: "Descriptions can be used to provide additional information about a field." }
                TextInput { label: "Password field", value: password(), on_change: move |value| password.set(value),
                    input_type: TextInputType::Password, autocomplete: "new-password", placeholder: "Enter a value" }
                TextInput { label: "Email field", value: email(), on_change: move |value| email.set(value),
                    input_type: TextInputType::Email, placeholder: "Enter a value" }
                TextInput { label: "Field tooltip", value: api_key(), on_change: move |value| api_key.set(value),
                    placeholder: "Enter your API key", label_tooltip: "Your unique API key for authentication. Keep this secret!" }
                TextInput { label: "Required field", value: required(), on_change: move |value| required.set(value),
                    placeholder: "Enter your username", is_required: true }
                TextInput { label: "Optional field", value: optional(), on_change: move |value| optional.set(value),
                    placeholder: "Enter your nickname", is_optional: true }
            }
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three, width: Some("300px".into()), max_width: Some("100%".into()),
                p { "Additional states listed in the Types example metadata" }
                TextInput { label: "Managed field", value: "Workspace default", is_disabled: true }
                TextInput { label: "Checking availability", value: "sarahc", is_loading: true }
            }
            h3 { "TextInput — Icon" }
            IconPattern {}
            h3 { "TextInput — Search" }
            div { id: "text-input-search-pattern", style: "width:300px;max-width:100%",
                Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three,
                    TextInput { id: "project-search", label: "Search field", value: search(),
                        placeholder: "Search projects…", start_icon: search_icon(), has_clear: true, on_change: move |value| search.set(value) }
                    TextInput { id: "project-filter", label: "Search field with value", value: filter(),
                        placeholder: "Filter…", start_icon: search_icon(), has_clear: true, on_change: move |value| filter.set(value) }
                }
            }
            h3 { "Search while loading" }
            TextInput { id: "project-loading-filter", label: "Project filter", value: loading_filter(), input_type: TextInputType::Search,
                placeholder: "Filter…", has_clear: true, is_loading: is_loading(), on_change: move |value| loading_filter.set(value) }
            button { id: "text-input-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            h3 { "TextInput — Sizes" }
            SizesPattern {}
            h3 { "TextInput — States" }
            StatesPattern {}
            h3 { "TextInput — Status variant" }
            StatusVariantPattern {}
            h3 { "Additional field behavior" }
            form { id: "text-input-form",
                TextInput { id: "disabled-text-input", label: "Disabled field", value: "Unavailable", is_disabled: true, is_read_only: true,
                    disabled_message: "This field is managed by your workspace.", has_clear: true, html_name: "disabled" }
                TextInput { id: "read-only-text-input", label: "Read-only field", value: "Reference", is_read_only: true, has_clear: true, html_name: "reference" }
            }
            FilterBarPattern {}
            ChangeActionPattern {}
        }
    }
}

#[component]
fn FilterBarPattern() -> Element {
    let mut filter = use_signal(String::new);
    rsx! {
        h3 { "Narrow filter bar" }
        HStack { id: "text-input-filter-bar", gap: SpacingStep::Two, wrap: StackWrap::Wrap,
            width: Some("220px".into()), max_width: Some("100%".into()),
            TextInput { id: "narrow-filter", label: "Filter projects", is_label_hidden: true,
                value: filter(), placeholder: "Filter projects…", on_change: move |value| filter.set(value) }
            button { r#type: "button", style: "flex: none", onclick: move |_| filter.set(String::new()), "Reset filter" }
        }
    }
}

#[component]
fn ChangeActionPattern() -> Element {
    let mut requests = use_signal(Vec::<Eval>::new);
    let mut events = use_signal(String::new);
    let mut is_mounted = use_signal(|| false);
    let mut should_cancel = use_signal(|| false);
    let mut enters = use_signal(|| 0);
    let mut keydowns = use_signal(|| 0);
    use_drop(move || {
        if let Ok(requests) = requests.try_peek() {
            for request in requests.iter() {
                let _ = request.send(false);
            }
        }
    });
    rsx! {
        h3 { "Optimistic edit" }
        p { "Edit the value, then finish the simulated requests to return to the saved text." }
        button { id: "text-input-mount-editor", r#type: "button", onclick: move |_| is_mounted.set(true), "Open editor" }
        if is_mounted() {
            TextInput { id: "text-input-action", label: "Project name", value: "Saved project", has_clear: true, has_auto_focus: true,
                on_change: move |_| events.write().push_str("change;"),
                on_change_event: move |event: Event<String>| {
                    if should_cancel() { event.prevent_default(); }
                },
                change_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                    Box::pin(async move {
                        let request = document::eval("await dioxus.recv();");
                        requests.write().push(request);
                        events.write().push_str("action;");
                        let _ = request.await;
                        events.write().push_str("settled;");
                    })
                },
                on_enter: move |_| enters += 1,
                onkeydown: move |_| keydowns += 1,
            }
            label { input { id: "text-input-cancel-action", r#type: "checkbox", checked: should_cancel(),
                onchange: move |event| should_cancel.set(event.checked()) } "Cancel new requests" }
            button { id: "text-input-finish-action", r#type: "button", disabled: requests.read().is_empty(),
                onclick: move |_| {
                    let mut requests = requests.write();
                    if !requests.is_empty() { let _ = requests.remove(0).send(true); }
                },
                "Finish oldest request"
            }
            output { id: "text-input-action-events", "{events}" }
            output { id: "text-input-key-events", "{enters}/{keydowns}" }
        }
    }
}

#[component]
fn IconPattern() -> Element {
    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    rsx! {
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three, width: Some("300px".into()), max_width: Some("100%".into()),
            TextInput { label: "Full name", value: name(), on_change: move |value| name.set(value), placeholder: "Sarah Chen",
                start_icon: outline_icon("M15.75 6a3.75 3.75 0 1 1-7.5 0 3.75 3.75 0 0 1 7.5 0ZM4.5 20.1a7.5 7.5 0 0 1 15 0 17.9 17.9 0 0 1-15 0Z") }
            TextInput { label: "Email", value: email(), on_change: move |value| email.set(value), input_type: TextInputType::Email,
                placeholder: "sarah@company.com", start_icon: outline_icon("M3 6h18v12H3zM3 7l9 6 9-6") }
            TextInput { label: "Password", value: password(), on_change: move |value| password.set(value), input_type: TextInputType::Password,
                placeholder: "Enter your password", start_icon: outline_icon("M6 11h12v9H6zM8.25 11V7a3.75 3.75 0 0 1 7.5 0v4M12 15v2") }
        }
    }
}

#[component]
fn SizesPattern() -> Element {
    let mut small = use_signal(String::new);
    let mut medium = use_signal(String::new);
    let mut large = use_signal(String::new);
    rsx! {
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three, width: Some("300px".into()), max_width: Some("100%".into()),
            TextInput { label: "Small", value: small(), on_change: move |value| small.set(value), placeholder: "Enter a value", size: ElementSize::Small }
            TextInput { label: "Medium", value: medium(), on_change: move |value| medium.set(value), placeholder: "Enter a value", size: ElementSize::Medium }
            TextInput { label: "Large", value: large(), on_change: move |value| large.set(value), placeholder: "Enter a value", size: ElementSize::Large }
        }
    }
}

#[component]
fn StatesPattern() -> Element {
    let mut error = use_signal(|| "sarah@".to_owned());
    let mut warning = use_signal(|| "sarah_chen".to_owned());
    let mut success = use_signal(|| "https://sarahchen.dev".to_owned());
    let mut error_only = use_signal(|| "test".to_owned());
    rsx! {
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three, width: Some("300px".into()), max_width: Some("100%".into()),
            TextInput { label: "Error message", value: error(), on_change: move |value| error.set(value), placeholder: "Enter a value",
                status: status(InputStatusType::Error, Some("Please enter a valid email address.")) }
            TextInput { label: "Warning message", value: warning(), on_change: move |value| warning.set(value), placeholder: "Enter a value",
                status: status(InputStatusType::Warning, Some("This username is already taken — try adding a number.")) }
            TextInput { label: "Success message", value: success(), on_change: move |value| success.set(value), placeholder: "Enter a value",
                status: status(InputStatusType::Success, Some("URL is valid and reachable.")) }
            TextInput { label: "Status without message", value: error_only(), on_change: move |value| error_only.set(value), placeholder: "Enter a value",
                status: status(InputStatusType::Error, None) }
            TextInput { label: "Disabled field", value: "", placeholder: "Enter a value", is_disabled: true }
            TextInput { label: "Loading field", value: "sarahc", is_loading: true }
        }
    }
}

#[component]
fn StatusVariantPattern() -> Element {
    let mut attached = use_signal(|| "sarah@".to_owned());
    let mut detached = use_signal(|| "sarah@".to_owned());
    let error = || {
        status(
            InputStatusType::Error,
            Some("Please enter a valid email address."),
        )
    };
    rsx! {
        HStack { gap: SpacingStep::Five, wrap: StackWrap::Wrap, width: Some("640px".into()), max_width: Some("100%".into()),
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Two,
                Text { text_type: TextType::LABEL, "attached (default)" }
                TextInput { label: "Email", value: attached(), on_change: move |value| attached.set(value),
                    placeholder: "you@example.com", status: error() }
                Text { text_type: TextType::SUPPORTING, "Message overlaps directly below the input." }
            }
            Stack { direction: StackDirection::Vertical, gap: SpacingStep::Two,
                Text { text_type: TextType::LABEL, "detached" }
                TextInput { label: "Email", value: detached(), on_change: move |value| detached.set(value),
                    placeholder: "you@example.com", status: error(), status_variant: FieldStatusPlacement::Detached }
                Text { text_type: TextType::SUPPORTING, "Message floats below as a separate element with spacing." }
            }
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

fn search_icon() -> Element {
    outline_icon("m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.197 5.197a7.5 7.5 0 0 0 10.606 10.606Z")
}

fn outline_icon(path: &'static str) -> Element {
    rsx! {
        Icon { size: IconSize::Small, icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
                stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: path }
            }
        } }
    }
}
