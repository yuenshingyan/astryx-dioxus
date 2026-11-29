use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use astryx_dioxus::{
    Card, FieldStatusInput, InputStatusType, Item, ItemDensity, MultiSelector, SelectorChoice,
    Token, VisuallyHidden,
};

#[component]
pub(super) fn MultiSelectorExamples() -> Element {
    let mut value = use_signal(Vec::<String>::new);
    let mut is_loading = use_signal(|| false);
    let mut is_rejected = use_signal(|| false);
    let status = is_rejected().then(|| FieldStatusInput {
        status_type: InputStatusType::Error,
        message: Some("Created is not available for this report.".into()),
        message_id: Some("multi-selector-columns-error".into()),
    });
    let options = ["Name", "Email", "Role", "Status", "Created"]
        .into_iter()
        .map(|column| SelectorChoice {
            value: column.into(),
            label: column.into(),
            is_disabled: false,
        })
        .collect();
    let selected = value().join(", ");
    rsx! {
        section { id: "multi-selector-examples",
            h2 { "Multi Selector" }
            form { onsubmit: move |event| event.prevent_default(),
                MultiSelector { label: "Columns", options, value: value(), html_name: "columns",
                    is_required: true, width: Some(300.into()), is_loading: is_loading(),
                    description: "Choose columns for the report.", status,
                    on_change: move |next: Vec<String>| {
                        let is_unavailable = next.iter().any(|column| column == "Created");
                        is_rejected.set(is_unavailable);
                        if !is_unavailable { value.set(next); }
                    },
                }
                output { "{selected}" }
            }
            button { id: "multi-selector-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            p { "This demo does not accept Created." }
            UseMultiComboboxHookUsage {}
        }
    }
}

const ISSUE_LABELS: &[(&str, &str)] = &[
    ("bug", "Bug"),
    ("docs", "Documentation"),
    ("a11y", "Accessibility"),
    ("perf", "Performance"),
    ("good-first-issue", "Good first issue"),
];

fn matching_issue_labels(query: &str) -> Vec<(&'static str, &'static str)> {
    let query = query.trim().to_lowercase();
    ISSUE_LABELS
        .iter()
        .copied()
        .filter(|(_, label)| label.to_lowercase().contains(&query))
        .collect()
}

// This input-owned hook is local to the example; it is not the public upstream hook API.
struct IssueLabelCombobox {
    query: Signal<String>,
    open: Signal<bool>,
    active: Signal<Option<usize>>,
    selected: Signal<Vec<&'static str>>,
    toggle: EventHandler<&'static str>,
}

fn use_issue_label_combobox() -> IssueLabelCombobox {
    let mut selected = use_signal(|| vec!["bug"]);
    IssueLabelCombobox {
        query: use_signal(String::new),
        open: use_signal(|| false),
        active: use_signal(|| None),
        selected,
        toggle: use_callback(move |value| {
            let mut next = selected.write();
            if next.contains(&value) {
                next.retain(|choice| choice != &value);
            } else {
                next.push(value);
            }
        }),
    }
}

#[component]
fn UseMultiComboboxHookUsage() -> Element {
    let IssueLabelCombobox {
        mut query,
        mut open,
        mut active,
        selected,
        toggle,
    } = use_issue_label_combobox();
    let id = use_hook(|| format!("issue-labels-{}", current_scope_id().0));
    let list_id = format!("{id}-list");
    let mut input_ref = use_signal(|| None::<MountedEvent>);
    let query_text = query();
    let matches = matching_issue_labels(&query_text);
    let keyboard_rows = matches.clone();
    let is_open = open();
    let active_index = active();
    let active_id = active_index
        .filter(|_| is_open)
        .map(|index| format!("{list_id}-{index}"));
    let selected = selected();
    let count_message = if is_open && !query_text.trim().is_empty() {
        match matches.len() {
            0 => "No labels match".into(),
            1 => "1 label".into(),
            count => format!("{count} labels"),
        }
    } else {
        String::new()
    };
    rsx! {
        section { id: "multi-combobox-issue-labels", h3 { "useMultiCombobox — Issue Labels" }
            Card { width: Some(360.into()),
                div { style: "display:grid; gap:var(--spacing-2)",
                    div { style: "display:flex; flex-wrap:wrap; gap:var(--spacing-1)",
                        for (value, label) in ISSUE_LABELS.iter().copied().filter(|(value, _)| selected.contains(value)) {
                            Token { key: "{value}", label,
                                on_remove: move |_| {
                                    toggle.call(value);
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
                            active.set((!matching_issue_labels(&next).is_empty()).then_some(0));
                            query.set(next);
                            open.set(true);
                        },
                        onclick: move |_| {
                            if *open.peek() || !matching_issue_labels(&query.peek()).is_empty() {
                                let should_open = !*open.peek();
                                open.set(should_open);
                                active.set(None);
                            }
                        },
                        onblur: move |_| { open.set(false); active.set(None); },
                        onkeydown: move |event: KeyboardEvent| {
                            if event.is_composing() { return; }
                            let current = *active.peek();
                            match event.key() {
                                Key::ArrowDown | Key::ArrowUp if !keyboard_rows.is_empty() => {
                                    event.prevent_default();
                                    open.set(true);
                                    let is_down = event.key() == Key::ArrowDown;
                                    let last = keyboard_rows.len() - 1;
                                    active.set(Some(match current {
                                        Some(index) if is_down => (index + 1).min(last),
                                        Some(index) => index.saturating_sub(1),
                                        None if is_down => 0,
                                        None => last,
                                    }));
                                }
                                Key::Enter if *open.peek() => {
                                    if let Some(&(value, _)) = current.and_then(|index| keyboard_rows.get(index)) {
                                        event.prevent_default();
                                        toggle.call(value);
                                    }
                                }
                                Key::Escape if *open.peek() => {
                                    event.prevent_default();
                                    open.set(false);
                                    active.set(None);
                                }
                                _ => {}
                            }
                        },
                    }
                    VisuallyHidden { role: "status", "aria-live": "polite", "{count_message}" }
                    if is_open {
                        ul { id: list_id.clone(), role: "listbox", "aria-label": "Labels", "aria-multiselectable": "true",
                            style: "list-style:none; margin:0; padding:0",
                            onmousedown: move |event| event.prevent_default(),
                            for (index, (value, label)) in matches.into_iter().enumerate() {
                                li { key: "{value}", id: "{list_id}-{index}", role: "option",
                                    "aria-checked": selected.contains(&value).to_string(),
                                    style: (active_index == Some(index)).then_some("background:var(--color-overlay-hover)"),
                                    onmousemove: move |_| active.set(Some(index)),
                                    onclick: move |_| toggle.call(value),
                                    Item { label, density: ItemDensity::Compact,
                                        end_content: selected.contains(&value).then(|| rsx! { span { "aria-hidden": "true", "✓" } }),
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
