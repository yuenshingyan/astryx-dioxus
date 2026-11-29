use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ComplexSelector, ComplexSelectorContent, ComplexSelectorRenderState, DateInput,
    FieldStatusInput, InputStatusType, TextInput, TimeInput, TreeListDensity, TreeListItemData,
    TreeListWithOptions,
};

type Blend = (&'static str, &'static str);
const FRUITS: [&str; 4] = ["Apple", "Pear", "Peach", "Plum"];
const RIPENESS: [&str; 4] = ["Crisp", "Tender", "Juicy", "Peak"];

#[component]
pub(super) fn ComplexSelectorExamples() -> Element {
    let mut value = use_signal(|| ("Apple", "Juicy"));
    let mut is_loading = use_signal(|| false);
    let (fruit, ripeness) = value();
    rsx! {
        section { id: "complex-selector-examples",
            h2 { "Complex Selector" }
            button { id: "complex-selector-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
            ComplexSelector { label: "Fruit blend", width: Some(280.into()), value: value(), is_loading: is_loading(),
                description: "Choose a fruit and ripeness in one control.",
                trigger_label: rsx! { "{fruit} · {ripeness}" },
                status: (ripeness == "Peak").then(|| FieldStatusInput {
                    status_type: InputStatusType::Warning,
                    message: Some("Use peak fruit today.".into()),
                    message_id: Some("fruit-blend-status".into()),
                }),
                on_change: move |next| value.set(next),
                content: |props: ComplexSelectorContent<Blend>| rsx! {
                    if props.is_open { FruitGrid { bindings: props } }
                },
            }
            h3 { "Deadline Picker" }
            DeadlinePicker {}
            h3 { "Tree Search" }
            TreeSearch {}
        }
    }
}

#[component]
fn FruitGrid(bindings: ComplexSelectorContent<Blend>) -> Element {
    let selected = FRUITS
        .iter()
        .position(|fruit| fruit == &bindings.value.0)
        .unwrap_or(0)
        * RIPENESS.len()
        + RIPENESS
            .iter()
            .position(|level| level == &bindings.value.1)
            .unwrap_or(0);
    let mut stop = use_signal(|| selected);
    let mut cells = use_signal(|| vec![None::<MountedEvent>; FRUITS.len() * RIPENESS.len()]);
    rsx! {
        table { role: "grid", "aria-label": "Fruit ripeness choices", style: "border-spacing:var(--spacing-1)",
            thead { tr { th { scope: "col", "Fruit" }
                for level in RIPENESS { th { scope: "col", "{level}" } }
            } }
            tbody {
                for (row, fruit) in FRUITS.into_iter().enumerate() {
                    tr { key: "{fruit}", th { scope: "row", "{fruit}" }
                        for (col, level) in RIPENESS.into_iter().enumerate() {
                            {
                                let index = row * RIPENESS.len() + col;
                                rsx! {
                                    td { key: "{level}", role: "presentation",
                                        button { r#type: "button", role: "gridcell", "aria-label": "{fruit}, {level}",
                                            "aria-selected": (bindings.value == (fruit, level)).to_string(),
                                            tabindex: if stop() == index { 0 } else { -1 },
                                            "data-autofocus": (selected == index).then_some("true"),
                                            onmounted: move |event| cells.write()[index] = Some(event),
                                            onfocus: move |_| stop.set(index),
                                            onkeydown: move |event: KeyboardEvent| {
                                                let next = match event.key() {
                                                    Key::ArrowLeft => col.checked_sub(1).map(|col| row * RIPENESS.len() + col),
                                                    Key::ArrowRight => (col + 1 < RIPENESS.len()).then_some(index + 1),
                                                    Key::ArrowUp => row.checked_sub(1).map(|row| row * RIPENESS.len() + col),
                                                    Key::ArrowDown => (row + 1 < FRUITS.len()).then_some(index + RIPENESS.len()),
                                                    Key::Home => Some(row * RIPENESS.len()),
                                                    Key::End => Some((row + 1) * RIPENESS.len() - 1),
                                                    _ => return,
                                                };
                                                event.prevent_default();
                                                if let Some(node) = next.and_then(|next| cells.peek()[next].clone()) {
                                                    spawn(async move { let _ = node.data().set_focus(true).await; });
                                                }
                                            },
                                            onclick: move |_| { bindings.on_change.call((fruit, level)); bindings.close.call(()); },
                                            "{level}"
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum DeadlinePreset {
    Today,
    NextWeek,
    Custom,
}

impl DeadlinePreset {
    fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::NextWeek => "Next week",
            Self::Custom => "Custom date",
        }
    }
}

#[derive(Clone, PartialEq)]
struct Deadline {
    preset: DeadlinePreset,
    date: String,
    time: String,
}

#[component]
fn DeadlinePicker() -> Element {
    let mut value = use_signal(|| Deadline {
        preset: DeadlinePreset::Today,
        date: "2026-04-06".into(),
        time: "17:00".into(),
    });
    let current = value();
    let text = match current.preset {
        DeadlinePreset::Custom => format!("{} at {}", current.date, current.time),
        preset => preset.label().to_owned(),
    };
    rsx! {
        ComplexSelector { label: "Deadline", value: current, width: Some(320.into()),
            description: "Choose a preset or set a custom date and time.",
            trigger_label: rsx! { "{text}" },
            on_change: move |next| value.set(next),
            render_content: move |(bindings, state): (ComplexSelectorContent<Deadline>, ComplexSelectorRenderState)| rsx! {
                if state.is_open { DeadlineDraft { bindings, radio_name: state.content_id } }
            },
        }
    }
}

#[component]
fn DeadlineDraft(bindings: ComplexSelectorContent<Deadline>, radio_name: String) -> Element {
    // The draft only lives while this popup is open; any dismissal discards it.
    let mut draft = use_signal(|| bindings.value.clone());
    let current = draft();
    rsx! {
        div { style: "display:grid;gap:var(--spacing-3)",
            fieldset {
                legend { "When is it due?" }
                for preset in [DeadlinePreset::Today, DeadlinePreset::NextWeek, DeadlinePreset::Custom] {
                    label { style: "display:block",
                        input { r#type: "radio", name: radio_name.clone(), checked: current.preset == preset,
                            "data-autofocus": (current.preset == preset).then_some("true"),
                            onchange: move |_| draft.write().preset = preset,
                        }
                        " {preset.label()}"
                    }
                }
            }
            if current.preset == DeadlinePreset::Custom {
                DateInput { label: "Date", value: Some(current.date), on_change: move |date| {
                    if let Some(date) = date { draft.write().date = date; }
                } }
                TimeInput { label: "Time", value: Some(current.time), on_change: move |time| {
                    if let Some(time) = time { draft.write().time = time; }
                } }
            }
            div { style: "display:flex;gap:var(--spacing-2)",
                Button { label: "Apply", onclick: move |_| { bindings.on_change.call(draft()); bindings.close.call(()); } }
                Button { label: "Cancel", onclick: move |_| bindings.close.call(()) }
            }
        }
    }
}

struct Folder {
    label: &'static str,
    path: &'static str,
    children: &'static [Folder],
}

const ACCESSIBILITY: Folder = Folder {
    label: "Accessibility",
    path: "/Teams/Design systems/Accessibility",
    children: &[],
};
const FOLDERS: &[Folder] = &[
    Folder {
        label: "Workspace",
        path: "/Workspace",
        children: &[
            Folder {
                label: "Research",
                path: "/Workspace/Research",
                children: &[
                    Folder {
                        label: "Field notes",
                        path: "/Workspace/Research/Field notes",
                        children: &[],
                    },
                    Folder {
                        label: "Interviews",
                        path: "/Workspace/Research/Interviews",
                        children: &[],
                    },
                ],
            },
            Folder {
                label: "Roadmap",
                path: "/Workspace/Roadmap",
                children: &[],
            },
        ],
    },
    Folder {
        label: "Teams",
        path: "/Teams",
        children: &[Folder {
            label: "Design systems",
            path: "/Teams/Design systems",
            children: &[ACCESSIBILITY],
        }],
    },
];

#[component]
fn TreeSearch() -> Element {
    let mut value = use_signal(|| ACCESSIBILITY.path);
    let selected = value();
    rsx! {
        ComplexSelector { label: "Destination", value: selected, width: Some(360.into()),
            description: "Search and browse nested folders.",
            trigger_label: rsx! { "{selected}" },
            on_change: move |next| value.set(next),
            content: |bindings: ComplexSelectorContent<&'static str>| rsx! {
                if bindings.is_open { DestinationSearch { bindings } }
            },
        }
    }
}

#[component]
fn DestinationSearch(bindings: ComplexSelectorContent<&'static str>) -> Element {
    let mut query = use_signal(String::new);
    let items = filter_destinations(FOLDERS, &query().trim().to_lowercase(), &bindings);
    rsx! {
        div { style: "display:grid;gap:var(--spacing-3)",
            TextInput { label: "Search destinations", is_label_hidden: true, value: query(), has_clear: true,
                placeholder: "Search folders or teams", on_change: move |text| query.set(text),
            }
            if items.is_empty() { p { "No matching destinations." } }
            else { TreeListWithOptions { label: "Destinations", items, density: TreeListDensity::Compact } }
        }
    }
}

fn filter_destinations(
    nodes: &'static [Folder],
    query: &str,
    bindings: &ComplexSelectorContent<&'static str>,
) -> Vec<TreeListItemData> {
    nodes
        .iter()
        .filter_map(|folder| {
            let children = filter_destinations(folder.children, query, bindings);
            if children.is_empty() && !folder.label.to_lowercase().contains(query) {
                return None;
            }
            let mut item = TreeListItemData::new(folder.path, folder.label);
            item.is_selected = bindings.value == folder.path;
            item.is_expanded = !children.is_empty();
            item.children = children;
            if item.children.is_empty() {
                let on_change = bindings.on_change;
                let close = bindings.close;
                item.onclick = Some(EventHandler::new(move |_| {
                    on_change.call(folder.path);
                    close.call(());
                }));
            }
            Some(item)
        })
        .collect()
}
