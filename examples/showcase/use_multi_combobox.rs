use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use astryx_dioxus::{
    Card, Item, ItemDensity, MultiComboboxCell, SelectorChoice, Token, UseMultiComboboxOptions,
    use_announce, use_multi_combobox,
};

const ISSUE_LABELS: &[(&str, &str)] = &[
    ("bug", "Bug"),
    ("docs", "Documentation"),
    ("a11y", "Accessibility"),
    ("perf", "Performance"),
    ("good-first-issue", "Good first issue"),
];

fn matching_issue_labels(query: &str) -> Vec<SelectorChoice> {
    let query = query.trim().to_lowercase();
    ISSUE_LABELS
        .iter()
        .filter(|(_, label)| label.to_lowercase().contains(&query))
        .map(|&(value, label)| SelectorChoice {
            value: value.into(),
            label: label.into(),
            is_disabled: false,
        })
        .collect()
}

fn toggle_value(mut selected: Signal<Vec<String>>, value: String) {
    let mut next = selected.write();
    if next.contains(&value) {
        next.retain(|choice| choice != &value);
    } else {
        next.push(value);
    }
}

#[component]
pub(super) fn UseMultiComboboxHookUsage() -> Element {
    let mut query = use_signal(String::new);
    let mut open = use_signal(|| false);
    let selected = use_signal(|| vec![String::from("bug")]);
    let mut input_ref = use_signal(|| None::<MountedEvent>);
    let id = use_hook(|| format!("issue-labels-{}", current_scope_id().0));
    let list_id = format!("{id}-list");
    let announce = use_announce(&id);
    let query_text = query();
    let matches = matching_issue_labels(&query_text);
    let has_matches = !matches.is_empty();
    let is_open = open();
    let toggle = use_callback(move |value| toggle_value(selected, value));
    let on_open = use_callback(move |_| {
        if has_matches {
            open.set(true);
        }
        has_matches
    });
    let on_close = use_callback(move |_| open.set(false));
    let mut options = UseMultiComboboxOptions::new(
        matches.clone(),
        list_id.clone(),
        is_open,
        on_open,
        on_close,
        toggle,
    );
    options.has_search = true;
    let combobox = use_multi_combobox(options);
    let on_trigger_click = combobox.on_trigger_click;
    let on_key_down = combobox.on_key_down;
    let active_index = combobox.highlighted_index;
    let active_id = combobox.active_descendant_id.clone();
    let has_active = active_id.is_some();
    let edit_combobox = combobox.clone();
    let blur_combobox = combobox.clone();
    let selected = selected();
    rsx! {
        section { id: "multi-combobox-issue-labels", h3 { "useMultiCombobox — Issue Labels" }
            Card { width: Some(360.into()),
                div { style: "display:grid; gap:var(--spacing-2)",
                    div { style: "display:flex; flex-wrap:wrap; gap:var(--spacing-1)",
                        for (value, label) in ISSUE_LABELS.iter().copied().filter(|(value, _)| selected.iter().any(|choice| choice.as_str() == *value)) {
                            Token { key: "{value}", label,
                                on_remove: move |_| {
                                    toggle.call(value.into());
                                    // The focused remove button is about to unmount.
                                    let event = input_ref.peek().clone();
                                    if let Some(event) = event {
                                        spawn(async move { let _ = event.data().set_focus(true).await; });
                                    }
                                }
                            }
                        }
                    }
                    label { r#for: id.clone(), "Labels" }
                    input { id, role: "combobox", r#type: "text", class: "astryx-selector__control",
                        "aria-autocomplete": "list", "aria-expanded": is_open.to_string(),
                        "aria-controls": is_open.then(|| list_id.clone()), "aria-activedescendant": active_id,
                        placeholder: "Filter labels", value: query_text,
                        onmounted: move |event| input_ref.set(Some(event)),
                        oninput: move |event| {
                            let next = event.value();
                            let is_new_query = next.trim() != query.peek().trim();
                            let count = matching_issue_labels(&next).len();
                            query.set(next);
                            open.set(true);
                            edit_combobox.set_highlighted_index(if count == 0 { -1 } else { 0 });
                            if is_new_query {
                                announce.call(match count {
                                    0 => "No labels match".into(),
                                    1 => "1 label".into(),
                                    count => format!("{count} labels"),
                                });
                            }
                        },
                        onclick: move |_| on_trigger_click.call(()),
                        onblur: move |_| { open.set(false); blur_combobox.set_highlighted_index(-1); },
                        onkeydown: move |event: KeyboardEvent| {
                            // Closed Enter must reach the hook to open without a highlight.
                            // Only preserve submission when the open list has nothing to toggle.
                            if matches!(event.key(), Key::Home | Key::End) || (event.key() == Key::Enter && is_open && !has_active) {
                                return;
                            }
                            on_key_down.call(event);
                        },
                    }
                    if is_open {
                        ul { id: list_id.clone(), role: "listbox", "aria-label": "Labels", "aria-multiselectable": "true",
                            style: "list-style:none; margin:0; padding:0",
                            onmousedown: move |event| event.prevent_default(),
                            for (index, item) in matches.into_iter().enumerate() {
                                {
                                    let id = combobox.get_item_id(index);
                                    let hover = combobox.clone();
                                    let value = item.value.clone();
                                    let label = item.label.clone();
                                    let is_selected = selected.contains(&value);
                                    rsx! {
                                        li { key: "{value}", id, role: "option",
                                            "aria-checked": is_selected.to_string(),
                                            style: (active_index == index as isize).then_some("background:var(--color-overlay-hover)"),
                                            onmousemove: move |_| hover.on_item_mouse_enter(&item, index, None),
                                            onclick: move |_| toggle.call(value.clone()),
                                            Item { label, density: ItemDensity::Compact,
                                                end_content: is_selected.then(|| rsx! { span { "aria-hidden": "true", "✓" } }),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn MultiComboboxGridExample() -> Element {
    let mut open = use_signal(|| false);
    let mut selected = use_signal(Vec::<String>::new);
    let mut detail = use_signal(|| None::<&'static str>);
    let items: Vec<_> = ["Archived", "Name", "Notes", "Owner", "Status"]
        .into_iter()
        .enumerate()
        .map(|(index, label)| SelectorChoice {
            value: label.into(),
            label: label.into(),
            is_disabled: index == 0,
        })
        .collect();
    let list_id = "multi-combobox-columns-grid";
    let is_open = open();
    let selection = selected();
    let toggle = use_callback(move |value| toggle_value(selected, value));
    let mut options = UseMultiComboboxOptions::new(
        items.clone(),
        list_id.into(),
        is_open,
        use_callback(move |_| {
            open.set(true);
            true
        }),
        use_callback(move |_| open.set(false)),
        toggle,
    );
    options.is_grid = true;
    options.has_value = !selection.is_empty();
    options.on_clear = Some(use_callback(move |_| selected.set(Vec::new())));
    options.row_has_action = Some(use_callback(|index| index < 2));
    let show_detail = use_callback(move |index| {
        detail.set(match index {
            0 => Some("Archived columns are managed by your administrator."),
            1 => Some("Name displays the full column title."),
            _ => None,
        })
    });
    options.on_activate_action = Some(show_detail);
    let combobox = use_multi_combobox(options);
    let press = combobox.on_trigger_click;
    let key_down = combobox.on_key_down;
    let active_id = combobox.active_descendant_id.clone();
    let blur_combobox = combobox.clone();
    let selected_text = selection.join(", ");
    rsx! {
        section { id: "multi-combobox-grid", h3 { "useMultiCombobox — Column Details" }
            Card { width: Some(360.into()),
                button { role: "combobox", r#type: "button", "aria-haspopup": "grid", "aria-label": "Columns with details",
                    "aria-expanded": is_open.to_string(), "aria-controls": is_open.then_some(list_id),
                    "aria-activedescendant": active_id.clone(),
                    onclick: move |_| press.call(()), onkeydown: move |event| key_down.call(event),
                    onblur: move |_| { open.set(false); blur_combobox.set_highlighted_index(-1); },
                    "Columns with details"
                }
                if is_open {
                    div { role: "grid", id: list_id, "aria-label": "Columns", "aria-multiselectable": "true",
                        style: "max-height:6rem; overflow-y:auto",
                        onmousedown: move |event| event.prevent_default(),
                        for (index, item) in items.into_iter().enumerate() {
                            {
                                let value = item.value.clone();
                                let label = item.label.clone();
                                let is_disabled = item.is_disabled;
                                let is_selected = selection.contains(&value);
                                let option_id = combobox.get_item_id(index);
                                let action_id = combobox.get_action_cell_id(index);
                                let is_option_active = active_id.as_ref() == Some(&option_id);
                                let is_action_active = active_id.as_ref() == Some(&action_id);
                                let option_hover = combobox.clone();
                                let action_hover = combobox.clone();
                                let action_item = item.clone();
                                rsx! {
                                    div { key: "{value}", role: "row", "aria-selected": is_selected.to_string(),
                                        style: "display:grid; grid-template-columns:1fr auto; min-height:2rem; align-items:stretch",
                                        div { id: option_id, role: "gridcell", "aria-disabled": is_disabled.then_some("true"),
                                            style: is_option_active.then_some("background:var(--color-overlay-hover)"),
                                            onmousemove: move |_| option_hover.on_item_mouse_enter(&item, index, None),
                                            onclick: move |_| { if !is_disabled { toggle.call(value.clone()); } },
                                            "{label}"
                                        }
                                        if index < 2 {
                                            div { id: action_id, role: "gridcell",
                                                style: is_action_active.then_some("background:var(--color-overlay-hover)"),
                                                onmousemove: move |_| action_hover.on_item_mouse_enter(&action_item, index, Some(MultiComboboxCell::Action)),
                                                button { r#type: "button", tabindex: -1, onclick: move |_| show_detail.call(index), "Details for {label}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p { "Selected: ", output { "{selected_text}" } }
                if let Some(detail) = detail() { p { role: "status", "{detail}" } }
            }
        }
    }
}
