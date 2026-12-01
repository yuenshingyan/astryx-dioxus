use dioxus::prelude::*;

use super::config::{
    PowerSearchClause, PowerSearchConfig, PowerSearchFilterValue, describe_filter,
};
use super::date_zone::PowerSearchDateContext;
use super::filter_editor::{EditTarget, FilterEditor};

#[component]
pub(super) fn NestedValues(
    config: PowerSearchConfig,
    date_context: PowerSearchDateContext,
    value: Option<PowerSearchFilterValue>,
    limit: usize,
    is_staged: bool,
    on_change: EventHandler<Option<PowerSearchFilterValue>>,
) -> Element {
    let mut filters = use_signal(|| match value {
        Some(PowerSearchFilterValue::Nested(filters)) => filters,
        _ => Vec::new(),
    });
    let mut target = use_signal(|| None::<EditTarget>);
    let mut field = use_signal(String::new);
    let publish = use_callback(move |()| {
        let next = filters.peek().clone();
        on_change.call((!next.is_empty()).then_some(PowerSearchFilterValue::Nested(next)));
    });
    let save = use_callback(move |next: PowerSearchClause| {
        let Some(editor) = target() else { return };
        if let Some(index) = editor.index {
            if let Some(filter) = filters.write().get_mut(index)
                && !filter.is_read_only
            {
                *filter = next;
            }
        } else {
            filters.write().push(next);
        }
        target.set(None);
        publish.call(());
    });
    let selected = target().and_then(|target| {
        let field = config
            .fields
            .iter()
            .find(|field| field.key == target.field)?
            .clone();
        Some((field, target.initial))
    });
    let is_editing = selected.is_some();
    let current = filters();
    rsx! {
        fieldset { class: "astryx-power-search__editor",
            legend { "Nested filters" }
            ul { class: "astryx-power-search__rows",
                for (index, filter) in current.iter().enumerate() {
                    {
                        let summary = describe_filter(filter, &config, 40, &date_context);
                        let edit = EditTarget { index: Some(index), field: filter.field.clone(), initial: Some(filter.clone()) };
                        rsx! { li { key: "{index}", class: "astryx-power-search__row",
                            if filter.is_read_only {
                                span { "{summary}" }
                            } else {
                                button { r#type: "button", disabled: is_editing, onclick: move |_| {
                                    target.set(Some(edit.clone()));
                                    on_change.call(None);
                                }, "{summary}" }
                                button { r#type: "button", disabled: is_editing, "aria-label": "Remove {summary}", onclick: move |_| {
                                    if filters.peek().get(index).is_some_and(|filter| !filter.is_read_only) {
                                        filters.write().remove(index);
                                        publish.call(());
                                    }
                                }, "Remove" }
                            }
                        } }
                    }
                }
            }
            if let Some((field, initial)) = selected {
                FilterEditor { field, config, date_context, initial, limit, is_staged, save_label: "Apply nested filter",
                    on_save: save, on_cancel: move |()| { target.set(None); publish.call(()); },
                }
            } else {
                div { class: "astryx-power-search__actions",
                    select { "aria-label": "Nested field", value: field(), onchange: move |event| field.set(event.value()),
                        option { value: "", disabled: true, "Select a field" }
                        for entry in config.fields.iter().filter(|entry| !entry.operators.is_empty()) {
                            option { key: "{entry.key}", value: entry.key.clone(), "{entry.label}" }
                        }
                    }
                    button { r#type: "button", disabled: !config.fields.iter().any(|entry| entry.key == field() && !entry.operators.is_empty()),
                        onclick: move |_| {
                            target.set(Some(EditTarget { index: None, field: field(), initial: None }));
                            on_change.call(None);
                        }, "Add nested filter"
                    }
                }
            }
        }
    }
}
