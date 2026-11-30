use dioxus::prelude::*;

use astryx_dioxus::{
    BaseTypeaheadOption, Button, ElementSize, FieldStatusInput, InputGroup, InputGroupText,
    InputStatusType, TimeInput, TimeInputPresentation, Typeahead,
};

// TextInput does not yet have a grouped rendering mode. Keep the native
// stand-in's styles local to the two catalog examples.
const DEMO_STYLES: &str = r#"
#input-group-examples .input-group-demo-control {
  flex: 1;
  min-inline-size: 0;
  margin-inline-start: calc(-1 * var(--border-width));
  padding-inline: var(--spacing-2);
  color: var(--color-text-primary);
  background: var(--color-background-surface);
  border: var(--border-width) solid var(--color-border-emphasized);
  border-radius: 0;
  font: inherit;
}
#input-group-examples .input-group-demo-control:last-child {
  border-start-end-radius: var(--radius-element);
  border-end-end-radius: var(--radius-element);
}
#input-group-examples .input-group-demo-control:focus-visible {
  outline: var(--focus-outline-width) var(--focus-outline-style) var(--focus-outline-color);
  z-index: 2;
}
"#;

#[component]
pub(super) fn InputGroupExamples() -> Element {
    rsx! {
        section { id: "input-group-examples", "data-astryx-theme": "neutral",
            style { {DEMO_STYLES} }
            h2 { "Input Group" }
            InputGroupBasic {}
            InputGroupShowcase {}
            InputGroupStates {}
        }
    }
}

#[component]
fn InputGroupBasic() -> Element {
    rsx! {
        h3 { "InputGroup — Basic" }
        div { style: "max-inline-size:320px",
            InputGroup { id: "input-group-basic", label: "Price",
                InputGroupText { "$" }
                input { class: "input-group-demo-control", "aria-label": "Price Amount in US dollars", placeholder: "0.00", inputmode: "decimal" }
                InputGroupText { "USD" }
            }
        }
    }
}

#[component]
fn InputGroupShowcase() -> Element {
    rsx! {
        h3 { "InputGroup" }
        div { style: "max-inline-size:400px;display:grid;gap:var(--spacing-4)",
            InputGroup { id: "input-group-showcase-price", label: "Price",
                InputGroupText { "$" }
                input { class: "input-group-demo-control", "aria-label": "Price Amount in US dollars", placeholder: "0.00", inputmode: "decimal" }
            }
            InputGroup { id: "input-group-showcase-url", label: "Website", dir: "ltr",
                InputGroupText { "https://" }
                input { class: "input-group-demo-control", "aria-label": "Website URL", placeholder: "example" }
                InputGroupText { ".com" }
            }
        }
    }
}

#[component]
fn InputGroupStates() -> Element {
    let mut selection = use_signal(|| None::<BaseTypeaheadOption>);
    let mut submitted = use_signal(|| None::<String>);
    let result = submitted();
    let mut time = use_signal(|| Some("09:00".to_owned()));
    let options = ["Design", "Support"]
        .into_iter()
        .map(|label| BaseTypeaheadOption {
            id: label.to_lowercase(),
            label: label.into(),
            description: None,
        })
        .collect();
    rsx! {
        h3 { "Button addon and status" }
        div { style: "max-inline-size:400px;display:grid;gap:var(--spacing-4)",
            InputGroup { id: "input-group-probe", label: "Search", description: "Search your workspace", size: ElementSize::Small,
                label_tooltip: "Only workspace projects are included.",
                status: FieldStatusInput { status_type: InputStatusType::Warning, message: Some("Results may be incomplete".into()), message_id: None },
                InputGroupText { "Project" }
                Typeahead { label: "Project name", options, value: selection(), on_change: move |next| selection.set(next), has_entries_on_focus: true }
                Button { id: "input-group-addon", label: "Search", onclick: move |_| {
                    submitted.set(selection().map(|item| item.label));
                } }
            }
            if let Some(project) = result {
                p { role: "status", "Selected project: {project}" }
            }
            InputGroup { id: "input-group-time", label: "Schedule", size: ElementSize::Small, is_required: true,
                InputGroupText { "From" }
                TimeInput { id: "input-group-time-control", label: "Start time", value: time(), on_change: move |next| time.set(next),
                    size: ElementSize::Large, presentation: TimeInputPresentation::TextInput,
                }
            }
        }
    }
}
