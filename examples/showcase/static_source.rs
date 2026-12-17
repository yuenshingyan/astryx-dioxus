use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    CreateStaticSourceOptions, TypeaheadOption, TypeaheadWithOptions,
    create_static_source_with_options,
};

#[component]
pub(super) fn StaticSourceExample() -> Element {
    let mut selected = use_signal(|| None::<TypeaheadOption>);
    let mut renders = use_signal(|| 0_u32);
    let source = use_hook(|| {
        let items = [
            ("home", "Go to Home", "Navigation", false),
            ("settings", "Open Settings", "Commands", false),
            ("unavailable", "Unavailable", "Commands", true),
        ]
        .into_iter()
        .map(|(id, label, group, is_disabled)| TypeaheadOption {
            id: id.into(),
            label: label.into(),
            group: Some(group.into()),
            description: None,
            is_disabled,
            element: None,
        })
        .collect();
        create_static_source_with_options(
            items,
            CreateStaticSourceOptions {
                keywords: Some(Rc::new(|item| match item.id.as_str() {
                    "home" => vec!["Start screen".into()],
                    "settings" => vec!["Configuration".into(), "Preferences".into()],
                    _ => Vec::new(),
                })),
            },
        )
        .try_into_search_source()
    });
    let source = match source {
        Ok(source) => source,
        Err(err) => return rsx! { p { role: "alert", "{err}" } },
    };
    let original = use_hook(|| source.clone());
    let is_stable = source == original;
    let selection = selected().map(|item| item.id).unwrap_or_default();
    rsx! {
        section { id: "static-source-example", "data-stable": is_stable.to_string(),
            h3 { "Static source — labels and aliases" }
            TypeaheadWithOptions {
                label: "Static command", search_source: source,
                has_entries_on_focus: true, debounce_ms: 0,
                value: selected(), on_change: move |value| selected.set(value),
            }
            output { id: "static-source-selection", "{selection}" }
            button { id: "static-source-render", onclick: move |_| renders += 1, "Render again" }
            output { id: "static-source-renders", "{renders}" }
        }
    }
}
