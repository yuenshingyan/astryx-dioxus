use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::config::{
    PowerSearchCustomEditorProps, PowerSearchEditorKind, PowerSearchEntity, PowerSearchFilterValue,
};
use super::date_editor::{AbsoluteDateEditor, RelativeDateEditor, SearchDateRangeEditor};
use super::date_zone::PowerSearchDateContext;
use crate::{BaseTypeahead, BaseTypeaheadOption, TimeInput, Token, TokenizerWithOptions};

#[component]
pub(super) fn ValueEditor(
    kind: PowerSearchEditorKind,
    value: Option<PowerSearchFilterValue>,
    on_change: EventHandler<Option<PowerSearchFilterValue>>,
    limit: usize,
    date_context: PowerSearchDateContext,
    is_staged: bool,
) -> Element {
    let id = use_hook(|| format!("astryx-power-value-{}", current_scope_id().0));
    let mut number = use_signal(|| match &value {
        Some(PowerSearchFilterValue::Integer(value)) => value.to_string(),
        Some(PowerSearchFilterValue::Float(value)) => value.to_string(),
        _ => String::new(),
    });
    let (paste_regex, should_sort) = match &kind {
        PowerSearchEditorKind::StringListWithTokenization {
            paste_regex,
            should_sort,
            ..
        }
        | PowerSearchEditorKind::EntityListWithTokenization {
            paste_regex,
            should_sort,
            ..
        } => (paste_regex.clone(), *should_sort),
        _ => (None, false),
    };
    match kind {
        PowerSearchEditorKind::Empty | PowerSearchEditorKind::Nested => rsx! {},
        PowerSearchEditorKind::DateAbsolute { is_date_only } => {
            let seconds = match value {
                Some(PowerSearchFilterValue::DateAbsolute { unix_seconds }) => Some(unix_seconds),
                _ => None,
            };
            rsx! { AbsoluteDateEditor { context: date_context, is_date_only: is_date_only.unwrap_or(true), is_staged, seconds, on_change } }
        }
        PowerSearchEditorKind::DateRelative {
            is_past_allowed,
            is_future_allowed,
        } => {
            let value = match value {
                Some(PowerSearchFilterValue::DateRelative(value)) => Some(value),
                _ => None,
            };
            rsx! { RelativeDateEditor { is_past_allowed: is_past_allowed.unwrap_or(true), is_future_allowed: is_future_allowed.unwrap_or(true), value, on_change } }
        }
        PowerSearchEditorKind::DateRange {
            interval_presets,
            relative_presets,
        } => {
            let value = match value {
                Some(PowerSearchFilterValue::DateRange(value)) => Some(value),
                _ => None,
            };
            rsx! { SearchDateRangeEditor { context: date_context, is_staged, value, interval_presets, relative_presets, on_change } }
        }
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
                    for (index, choice) in options.iter().enumerate() { option { key: "{index}", value: "{index}", selected: selected == Some(index), "{choice.label}" } }
                }
            }
        }
        PowerSearchEditorKind::StringList(source)
        | PowerSearchEditorKind::StringListWithTokenization { source, .. } => {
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
            rsx! { ListValues { options, values, is_arbitrary, limit, paste_regex, should_sort,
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
            rsx! { ListValues { options, values, limit: usize::MAX,
                on_change: move |values: Vec<String>| on_change.call((!values.is_empty()).then_some(PowerSearchFilterValue::EnumList(values)))
            } }
        }
        PowerSearchEditorKind::EntityList {
            entities,
            is_arbitrary_string_allowed,
            render_item,
        }
        | PowerSearchEditorKind::EntityListWithTokenization {
            entities,
            is_arbitrary_string_allowed,
            render_item,
            ..
        } => {
            let values = match value {
                Some(PowerSearchFilterValue::EntityList(values)) => values,
                _ => Vec::new(),
            };
            rsx! { EntityValues { entities, values, is_arbitrary_string_allowed, render_item, limit, paste_regex, should_sort,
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
    limit: usize,
    #[props(default)] is_arbitrary: bool,
    #[props(default)] paste_regex: Option<String>,
    #[props(default)] should_sort: bool,
) -> Element {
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
    let publish = use_callback(move |mut next: Vec<String>| {
        if should_sort {
            next.sort();
        }
        on_change.call(next);
    });
    let suggestions = options.clone();
    let paste = move |parts: Vec<String>| {
        let mut next = values.clone();
        for part in parts {
            let id = suggestions
                .iter()
                .find(|item| item.id == part || item.label == part)
                .map(|item| item.id.clone())
                .or(is_arbitrary.then_some(part));
            if let Some(id) = id
                && !next.contains(&id)
            {
                next.push(id);
            }
        }
        if next != values {
            publish.call(next);
        }
    };
    rsx! {
        PasteValues { paste_regex, on_values: paste,
            TokenizerWithOptions { label: "Values", options, value: tokens, has_entries_on_focus: true, has_create: is_arbitrary,
                is_label_hidden: true, max_menu_items: limit,
                on_change: move |(values, _): (Vec<BaseTypeaheadOption>, _)| publish.call(values.into_iter().map(|value| value.id).collect()),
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
    paste_regex: Option<String>,
    should_sort: bool,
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
    let publish = use_callback(move |mut next: Vec<PowerSearchEntity>| {
        if should_sort {
            next.sort_by(|left, right| left.label.cmp(&right.label));
        }
        on_change.call(next);
    });
    let append = use_callback(move |items: Vec<PowerSearchEntity>| {
        let mut next = values.clone();
        for item in items {
            if !next.iter().any(|value| value.id == item.id) {
                next.push(item);
            }
        }
        if next != values {
            publish.call(next);
            query.set(String::new());
        }
    });
    let paste = move |parts: Vec<String>| {
        let items = parts
            .into_iter()
            .filter_map(|part| {
                entities
                    .iter()
                    .find(|entity| entity.id == part || entity.label == part)
                    .cloned()
                    .or_else(|| {
                        is_arbitrary_string_allowed.then(|| PowerSearchEntity {
                            id: part.clone(),
                            label: part,
                            photo: None,
                        })
                    })
            })
            .collect();
        append.call(items);
    };
    rsx! {
        div { class: "astryx-power-search__value",
            for (index, entity) in selected.iter().enumerate() {
                {
                    let mut next = remaining.clone();
                    next.remove(index);
                    rsx! { Token { key: "{entity.id}", label: entity.label.clone(), on_remove: move |_| publish.call(next.clone()) } }
                }
            }
        }
        PasteValues { paste_regex, on_values: paste,
            input { "aria-label": "Search entities", value: query(), oninput: move |event| query.set(event.value()) }
        }
        div { class: "astryx-power-search__result-list",
            for entity in matching {
                {
                    let content = render_item.map_or_else(|| rsx! { "{entity.label}" }, |render| render.call(entity.clone()));
                    let label = entity.label.clone();
                    rsx! { button { key: "{entity.id}", r#type: "button", "aria-label": label, onclick: move |_| append.call(vec![entity.clone()]), {content} } }
                }
            }
            if is_arbitrary_string_allowed && !needle.is_empty() {
                button { r#type: "button", onclick: move |_| {
                    let label = query.read().trim().to_owned();
                    if !label.is_empty() { append.call(vec![PowerSearchEntity { id: label.clone(), label, photo: None }]); }
                }, "Add entered value" }
            }
        }
    }
}

#[component]
fn PasteValues(
    paste_regex: Option<String>,
    on_values: EventHandler<Vec<String>>,
    children: Element,
) -> Element {
    if let Some(pattern) = paste_regex.filter(|pattern| !pattern.is_empty()) {
        rsx! { PasteListener { key: "{pattern}", pattern, on_values, {children} } }
    } else {
        children
    }
}

#[component]
fn PasteListener(
    pattern: String,
    on_values: EventHandler<Vec<String>>,
    children: Element,
) -> Element {
    let id = use_hook(|| format!("astryx-power-paste-{}", current_scope_id().0));
    let mount_id = id.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    let publish = use_callback(move |values| on_values.call(values));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        div { id, onmounted: move |_| {
            let mut eval = document::eval(include_str!("list_paste.js"));
            let _ = eval.send((&mount_id, &pattern));
            controller.set(Some(eval));
            spawn(async move {
                while let Ok(values) = eval.recv::<Vec<String>>().await { publish.call(values); }
            });
        }, {children} }
    }
}
