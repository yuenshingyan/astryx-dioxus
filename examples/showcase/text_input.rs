use dioxus::prelude::*;

use astryx_dioxus::{
    FieldStatusInput, FieldStatusPlacement, Icon, IconSize, InputStatusType, SpacingStep, Stack,
    StackDirection, TextInput, TextInputType,
};

#[component]
pub(super) fn TextInputExamples() -> Element {
    let mut name = use_signal(String::new);
    let mut search = use_signal(String::new);
    let mut filter = use_signal(|| "design systems".to_owned());
    let mut loading_filter = use_signal(|| "Design systems".to_owned());
    let mut is_loading = use_signal(|| false);
    rsx! {
        section { id: "text-input-examples",
            h2 { "TextInput" }
            h3 { "Showcase" }
            TextInput { id: "name-input", label: "Name", value: name(), placeholder: "Enter your name", width: Some("320px".into()), on_change: move |value| name.set(value) }
            output { id: "name-input-preview", "{name}" }
            h3 { "Types" }
            TextInput { label: "Password field", value: "", input_type: TextInputType::Password, autocomplete: "new-password" }
            TextInput { id: "email-input", label: "Email field", value: "example", input_type: TextInputType::Email, description: "Use a work email.",
                status: FieldStatusInput { status_type: InputStatusType::Error, message: Some("Enter a valid email address.".into()), message_id: None },
                status_variant: FieldStatusPlacement::Detached,
            }
            h3 { "Search" }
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
            h3 { "States" }
            TextInput { label: "Display name", value: "Sam",
                status: FieldStatusInput { status_type: InputStatusType::Success, message: Some("Display name is available.".into()), message_id: None },
            }
            form { id: "text-input-form",
                TextInput { id: "disabled-text-input", label: "Disabled field", value: "Unavailable", is_disabled: true, has_clear: true, html_name: "disabled" }
                TextInput { label: "Read-only field", value: "Reference", is_read_only: true, has_clear: true, html_name: "reference" }
            }
        }
    }
}

fn search_icon() -> Element {
    rsx! {
        Icon { size: IconSize::Small, icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
                stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.197 5.197a7.5 7.5 0 0 0 10.606 10.606Z" }
            }
        } }
    }
}
