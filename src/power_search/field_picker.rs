use dioxus::prelude::*;

use super::config::{
    PowerSearchClause, PowerSearchConfig, PowerSearchEditorKind, PowerSearchFilterValue,
};

#[derive(Clone, PartialEq)]
pub(super) enum FieldSelection {
    Field(String),
    Content(PowerSearchClause),
}

#[component]
pub(super) fn FieldPicker(
    id: String,
    label: String,
    placeholder: String,
    config: PowerSearchConfig,
    on_select: EventHandler<FieldSelection>,
    limit: usize,
    is_disabled: bool,
    is_read_only: bool,
    #[props(default)] is_inline: bool,
    #[props(default)] described_by: Option<String>,
    #[props(default)] is_invalid: bool,
    #[props(default)] has_disabled_message: bool,
    #[props(default)] menu_width: Option<u32>,
    #[props(default)] on_mount: EventHandler<MountedEvent>,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut is_open = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    let raw = query.read().trim().to_owned();
    let needle = raw.to_lowercase();
    let is_blocked = is_disabled || is_read_only;
    let is_expanded = !is_blocked && (is_open() || is_inline);
    let listbox = format!("{id}-options");
    let content = (!raw.is_empty()).then_some(()).and_then(|()| {
        let key = config.content_search_field_key.as_ref()?;
        let field = config.fields.iter().find(|field| &field.key == key)?;
        let operator = field.default_operator()?;
        let PowerSearchEditorKind::String(source) = &operator.kind else {
            return None;
        };
        if source.as_ref().is_some_and(|source| {
            !source.is_arbitrary_string_allowed && !source.suggestions.contains(&raw)
        }) {
            return None;
        }
        Some(PowerSearchClause {
            field: key.clone(),
            operator: operator.key.clone(),
            value: PowerSearchFilterValue::String(raw.clone()),
            is_read_only: false,
        })
    });
    let max_results = if needle.is_empty() { 1000 } else { limit };
    let mut matches = config
        .fields
        .iter()
        .filter(|field| !field.operators.is_empty() && field.label.to_lowercase().contains(&needle))
        .map(|field| {
            (
                field.label.clone(),
                FieldSelection::Field(field.key.clone()),
            )
        });
    let results = content
        .clone()
        .map(|filter| {
            (
                format!("Search for ‘{raw}’"),
                FieldSelection::Content(filter),
            )
        })
        .into_iter()
        .chain(&mut matches)
        .take(max_results)
        .collect::<Vec<_>>();
    let count = results.len();
    let position = active().filter(|index| *index < count);
    let active_id = position
        .filter(|_| is_expanded)
        .map(|index| format!("{listbox}-{index}"));
    let accept = use_callback(move |selection| {
        is_open.set(false);
        active.set(None);
        query.set(String::new());
        on_select.call(selection);
    });
    let active_selection = position
        .and_then(|index| results.get(index))
        .map(|(_, selection)| selection.clone());
    let width = menu_width.map(|width| format!("inline-size:{width}px"));
    rsx! {
        div { class: "astryx-power-search__picker", "data-inline": is_inline.then_some("true"),
            input { id, r#type: "text", role: "combobox", "aria-label": label, "aria-autocomplete": "list", "aria-controls": listbox.clone(),
                "aria-expanded": is_expanded.to_string(), "aria-activedescendant": active_id, "aria-describedby": described_by,
                "aria-invalid": is_invalid.then_some("true"), "aria-disabled": is_disabled.then_some("true"),
                disabled: is_disabled && !has_disabled_message, readonly: is_blocked,
                autocomplete: "off", placeholder, value: query(), onmounted: move |event| on_mount.call(event),
                onfocus: move |_| { if !is_blocked { is_open.set(true); } },
                onblur: move |_| { is_open.set(false); active.set(None); },
                oninput: move |event| {
                    if !is_blocked { query.set(event.value()); active.set(None); is_open.set(true); }
                },
                onkeydown: move |event: KeyboardEvent| {
                    if is_blocked || event.is_composing() || !event.default_action_enabled() { return; }
                    match event.key() {
                        Key::ArrowDown | Key::ArrowUp if count > 0 => {
                            let next = if event.key() == Key::ArrowDown {
                                position.map_or(0, |index| (index + 1) % count)
                            } else { position.map_or(count - 1, |index| (index + count - 1) % count) };
                            active.set(Some(next));
                            is_open.set(true);
                        }
                        Key::Escape if is_expanded && !is_inline => { is_open.set(false); active.set(None); }
                        Key::Enter if is_expanded => {
                            if let Some(selection) = active_selection.clone().or_else(|| content.clone().map(FieldSelection::Content)) {
                                accept.call(selection);
                            } else { return; }
                        }
                        _ => return,
                    }
                    event.prevent_default();
                },
                ..attributes,
            }
            div { class: "astryx-power-search__result-list", hidden: !is_expanded, style: width,
                div { id: listbox.clone(), role: "listbox", "aria-label": "Filters",
                    for (index, (label, selection)) in results.into_iter().enumerate() {
                        div { key: "{index}", id: "{listbox}-{index}", role: "option", "aria-selected": (position == Some(index)).to_string(),
                            onmousedown: move |event| event.prevent_default(), onclick: move |_| accept.call(selection.clone()), "{label}" }
                    }
                }
                if count == 0 { span { role: "status", "No results" } }
            }
        }
    }
}
