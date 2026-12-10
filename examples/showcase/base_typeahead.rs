use dioxus::prelude::*;

use astryx_dioxus::{BaseTypeahead, BaseTypeaheadOption};

#[component]
pub(super) fn BaseTypeaheadExamples() -> Element {
    let mut value = use_signal(|| None::<BaseTypeaheadOption>);
    let options = [
        ("react", "React", "UI library"),
        ("remix", "Remix", "Web framework"),
        ("next", "Next.js", "Web framework"),
    ]
    .into_iter()
    .map(|(id, label, description)| BaseTypeaheadOption {
        id: id.into(),
        label: label.into(),
        description: Some(description.into()),
    })
    .collect();
    rsx! {
        section { id: "base-typeahead-examples",
            h2 { "Base Typeahead" }
            div { style: "max-inline-size:360px",
                BaseTypeahead { label: "Search frameworks", placeholder: "Search frameworks…",
                    options, value: value(), on_change: move |next| value.set(next), has_entries_on_focus: true }
            }
            ControlledSelectionExample {}
        }
    }
}

#[component]
fn ControlledSelectionExample() -> Element {
    let options: Vec<_> = [("react", "React"), ("next", "Next.js")]
        .into_iter()
        .map(|(id, label)| BaseTypeaheadOption {
            id: id.into(),
            label: label.into(),
            description: None,
        })
        .collect();
    let mut value = use_signal(|| Some(options[0].clone()));
    let mut requested = use_signal(String::new);
    rsx! {
        div { id: "base-typeahead-controlled", style: "max-inline-size:360px",
            h3 { "Caller-owned selection" }
            p { "Selection requests are reported but declined; clear changes the caller's value." }
            BaseTypeahead {
                label: "Controlled framework", options, value: value(),
                has_entries_on_focus: true,
                // Intentionally do not accept the request into the controlled value.
                on_change: move |next: Option<BaseTypeaheadOption>| {
                    requested.set(next.map_or_else(String::new, |item| item.id));
                },
            }
            output { id: "base-typeahead-requested", "{requested}" }
            output { id: "base-typeahead-selected",
                "{value().map_or_else(String::new, |item| item.id)}"
            }
            button { r#type: "button", onclick: move |_| value.set(None), "Clear controlled framework" }
        }
    }
}
