use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::config::{
    PowerSearchCustomEditorProps, PowerSearchEditorKind, PowerSearchEntity, PowerSearchFilterValue,
};
use crate::{BaseTypeahead, BaseTypeaheadOption, TimeInput, Token, Tokenizer};

#[component]
pub(super) fn ValueEditor(
    kind: PowerSearchEditorKind,
    value: Option<PowerSearchFilterValue>,
    on_change: EventHandler<Option<PowerSearchFilterValue>>,
    limit: usize,
) -> Element {
    let id = use_hook(|| format!("astryx-power-value-{}", current_scope_id().0));
    let mut number = use_signal(|| match &value {
        Some(PowerSearchFilterValue::Integer(value)) => value.to_string(),
        Some(PowerSearchFilterValue::Float(value)) => value.to_string(),
        _ => String::new(),
    });
    match kind {
        PowerSearchEditorKind::Empty => rsx! {},
        PowerSearchEditorKind::String(source) => {
            let text = match value {
                Some(PowerSearchFilterValue::String(value)) => value,
                _ => String::new(),
            };
            let suggestions = match source {
                Some(source) if !source.is_arbitrary_string_allowed => {
                    let options: Vec<_> = source
                        .suggestions
                        .into_iter()
                        .map(|value| option(value.clone(), value))
                        .collect();
                    let selected = options.iter().find(|item| item.id == text).cloned();
                    return rsx! { BaseTypeahead { label: "Value", options, value: selected,
                        has_entries_on_focus: true, max_menu_items: limit,
                        on_change: move |item: Option<BaseTypeaheadOption>| on_change.call(item.map(|item| PowerSearchFilterValue::String(item.id)))
                    } };
                }
                // Arbitrary input is valid even when it does not occur in the suggestions.
                Some(source) => source.suggestions,
                None => Vec::new(),
            };
            rsx! {
                input { "aria-label": "Value", value: text, list: id.clone(), oninput: move |event| {
                    let text = event.value();
                    on_change.call((!text.trim().is_empty()).then_some(PowerSearchFilterValue::String(text)));
                } }
                datalist { id, for suggestion in suggestions.into_iter().take(limit) { option { value: suggestion } } }
            }
        }
        PowerSearchEditorKind::Integer(bounds) => {
            let min = bounds.min.map(|value| value.to_string());
            let max = bounds.max.map(|value| value.to_string());
            let units = bounds.units.clone();
            rsx! { div { class: "astryx-power-search__value",
                input { r#type: "number", "aria-label": "Value", value: number(), min, max, step: "1",
                    oninput: move |event| {
                        let raw = event.value();
                        on_change.call(raw.parse().ok().filter(|&value| bounds.allows(value)).map(PowerSearchFilterValue::Integer));
                        number.set(raw);
                    }
                }
                {units}
            } }
        }
        PowerSearchEditorKind::Float(bounds) => {
            let min = bounds.min.map(|value| value.to_string());
            let max = bounds.max.map(|value| value.to_string());
            let units = bounds.units.clone();
            rsx! { div { class: "astryx-power-search__value",
                input { r#type: "number", "aria-label": "Value", value: number(), min, max, step: "any",
                    oninput: move |event| {
                        let raw = event.value();
                        on_change.call(raw.parse::<f64>().ok().filter(|&value| value.is_finite() && bounds.allows(value)).map(PowerSearchFilterValue::Float));
                        number.set(raw);
                    }
                }
                {units}
            } }
        }
        PowerSearchEditorKind::Time { min, max } => {
            let value = match value {
                Some(PowerSearchFilterValue::Time(value)) => Some(value),
                _ => None,
            };
            rsx! { TimeInput { label: "Value", value, min, max, has_seconds: true,
                on_change: move |value: Option<String>| on_change.call(value.map(PowerSearchFilterValue::Time))
            } }
        }
        PowerSearchEditorKind::Enum(choices) => {
            let selected = match value {
                Some(PowerSearchFilterValue::Enum(value)) => {
                    choices.iter().position(|choice| choice.value == value)
                }
                _ => None,
            };
            let options = choices.clone();
            rsx! {
                select { "aria-label": "Value", value: selected.map(|index| index.to_string()).unwrap_or_default(),
                    onchange: move |event| {
                        let selected = event.value().parse::<usize>().ok().and_then(|index| choices.get(index));
                        on_change.call(selected.map(|choice| PowerSearchFilterValue::Enum(choice.value.clone())));
                    },
                    option { value: "", disabled: true, selected: selected.is_none(), "Select a value" }
                    for (index, choice) in options.iter().enumerate() { option { key: "{index}", value: "{index}", "{choice.label}" } }
                }
            }
        }
        PowerSearchEditorKind::StringList(source) => {
            let values = match value {
                Some(PowerSearchFilterValue::StringList(values)) => values,
                _ => Vec::new(),
            };
            let is_arbitrary = source
                .as_ref()
                .is_none_or(|source| source.is_arbitrary_string_allowed);
            let options = source
                .map(|source| {
                    source
                        .suggestions
                        .into_iter()
                        .map(|value| option(value.clone(), value))
                        .collect()
                })
                .unwrap_or_default();
            rsx! { ListValues { options, values, is_arbitrary,
                on_change: move |values: Vec<String>| on_change.call((!values.is_empty()).then_some(PowerSearchFilterValue::StringList(values)))
            } }
        }
        PowerSearchEditorKind::EnumList(choices) => {
            let values = match value {
                Some(PowerSearchFilterValue::EnumList(values)) => values,
                _ => Vec::new(),
            };
            let options = choices
                .into_iter()
                .map(|choice| option(choice.value, choice.label))
                .collect();
            rsx! { ListValues { options, values,
                on_change: move |values: Vec<String>| on_change.call((!values.is_empty()).then_some(PowerSearchFilterValue::EnumList(values)))
            } }
        }
        PowerSearchEditorKind::EntityList {
            entities,
            is_arbitrary_string_allowed,
            render_item,
        } => {
            let values = match value {
                Some(PowerSearchFilterValue::EntityList(values)) => values,
                _ => Vec::new(),
            };
            rsx! { EntityValues { entities, values, is_arbitrary_string_allowed, render_item, limit,
                on_change: move |values: Vec<PowerSearchEntity>| on_change.call((!values.is_empty()).then_some(PowerSearchFilterValue::EntityList(values)))
            } }
        }
        PowerSearchEditorKind::Custom { editor, .. } => editor.call(PowerSearchCustomEditorProps {
            value: match value {
                Some(PowerSearchFilterValue::Custom(value)) => Some(value),
                _ => None,
            },
            is_disabled: false,
            placeholder: "Enter a value".into(),
            on_change: Callback::new(move |value: Option<String>| {
                on_change.call(value.map(PowerSearchFilterValue::Custom))
            }),
        }),
    }
}

fn option(id: String, label: String) -> BaseTypeaheadOption {
    BaseTypeaheadOption {
        id,
        label,
        description: None,
    }
}

#[component]
fn ListValues(
    options: Vec<BaseTypeaheadOption>,
    values: Vec<String>,
    on_change: EventHandler<Vec<String>>,
    #[props(default)] is_arbitrary: bool,
) -> Element {
    let mut text = use_signal(String::new);
    let tokens = values
        .iter()
        .map(|value| {
            options
                .iter()
                .find(|item| &item.id == value)
                .cloned()
                .unwrap_or_else(|| option(value.clone(), value.clone()))
        })
        .collect();
    let available = options
        .into_iter()
        .filter(|item| !values.contains(&item.id))
        .collect();
    let mut add = move || {
        let value = text.read().trim().to_owned();
        if is_arbitrary && !value.is_empty() && !values.contains(&value) {
            let mut next = values.clone();
            next.push(value);
            on_change.call(next);
            text.set(String::new());
        }
    };
    rsx! {
        Tokenizer { label: "Values", options: available, value: tokens, has_entries_on_focus: true,
            on_change: move |(values, _): (Vec<BaseTypeaheadOption>, _)| on_change.call(values.into_iter().map(|value| value.id).collect()),
        }
        if is_arbitrary {
            form { class: "astryx-power-search__value", onsubmit: move |event: FormEvent| { event.prevent_default(); add(); },
                input { "aria-label": "New value", value: text(), oninput: move |event| text.set(event.value()) }
                button { r#type: "submit", disabled: text.read().trim().is_empty(), "Add value" }
            }
        }
    }
}

#[component]
fn EntityValues(
    entities: Vec<PowerSearchEntity>,
    values: Vec<PowerSearchEntity>,
    is_arbitrary_string_allowed: bool,
    render_item: Option<Callback<PowerSearchEntity, Element>>,
    limit: usize,
    on_change: EventHandler<Vec<PowerSearchEntity>>,
) -> Element {
    let mut query = use_signal(String::new);
    let needle = query.read().trim().to_lowercase();
    let selected = values.clone();
    let remaining = values.clone();
    let matching = entities
        .iter()
        .filter(|entity| {
            !values.iter().any(|value| value.id == entity.id)
                && entity.label.to_lowercase().contains(&needle)
        })
        .take(limit)
        .cloned()
        .collect::<Vec<_>>();
    let add = use_callback(move |entity: PowerSearchEntity| {
        if values.iter().any(|value| value.id == entity.id) {
            return;
        }
        let mut next = values.clone();
        next.push(entity);
        on_change.call(next);
        query.set(String::new());
    });
    rsx! {
        div { class: "astryx-power-search__value",
            for (index, entity) in selected.iter().enumerate() {
                {
                    let mut next = remaining.clone();
                    next.remove(index);
                    rsx! { Token { key: "{entity.id}", label: entity.label.clone(), on_remove: move |_| on_change.call(next.clone()) } }
                }
            }
        }
        input { "aria-label": "Search entities", value: query(), oninput: move |event| query.set(event.value()) }
        div { class: "astryx-power-search__result-list",
            for entity in matching {
                {
                    let content = render_item.map_or_else(|| rsx! { "{entity.label}" }, |render| render.call(entity.clone()));
                    let label = entity.label.clone();
                    rsx! { button { key: "{entity.id}", r#type: "button", "aria-label": label, onclick: move |_| add.call(entity.clone()), {content} } }
                }
            }
            if is_arbitrary_string_allowed && !needle.is_empty() {
                button { r#type: "button", onclick: move |_| {
                    let label = query.read().trim().to_owned();
                    if !label.is_empty() { add.call(PowerSearchEntity { id: label.clone(), label, photo: None }); }
                }, "Add entered value" }
            }
        }
    }
}
