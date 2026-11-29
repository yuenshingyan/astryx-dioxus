use dioxus::prelude::*;

use astryx_dioxus::{
    PowerSearch, PowerSearchChange, PowerSearchChoice, PowerSearchClause, PowerSearchConfig,
    PowerSearchConfiguredField, PowerSearchConfiguredOperator, PowerSearchEditorKind,
    PowerSearchEntity, PowerSearchField, PowerSearchFilter, PowerSearchFilterValue,
    PowerSearchOperator, PowerSearchOperatorLabel, PowerSearchPresentation, PowerSearchValue,
    PowerSearchValueKind, PowerSearchWithConfig,
};

#[component]
pub(super) fn PowerSearchExamples() -> Element {
    let mut filters = use_signal(|| {
        vec![
            PowerSearchFilter {
                field: "status".into(),
                operator: "is".into(),
                value: PowerSearchValue::Enum("open".into()),
            },
            PowerSearchFilter {
                field: "title".into(),
                operator: "contains".into(),
                value: PowerSearchValue::Text("dashboard".into()),
            },
        ]
    });
    let fields = vec![
        PowerSearchField {
            key: "status".into(),
            label: "Status".into(),
            operators: vec![PowerSearchOperator {
                key: "is".into(),
                label: "is".into(),
                kind: PowerSearchValueKind::Enum(
                    [
                        ("open", "Open"),
                        ("in_progress", "In Progress"),
                        ("closed", "Closed"),
                    ]
                    .into_iter()
                    .map(|(value, label)| PowerSearchChoice {
                        value: value.into(),
                        label: label.into(),
                    })
                    .collect(),
                ),
            }],
        },
        PowerSearchField {
            key: "title".into(),
            label: "Title".into(),
            operators: vec![PowerSearchOperator {
                key: "contains".into(),
                label: "contains".into(),
                kind: PowerSearchValueKind::Text,
            }],
        },
    ];
    rsx! {
        section { id: "power-search-examples",
            h2 { "Power Search" }
            div { style: "max-inline-size:400px",
                PowerSearch { label: "Search filters", fields, filters: filters(),
                    on_change: move |next| filters.set(next), placeholder: "Search by status, title...",
                }
            }
            PowerSearchShowcase {}
            PowerSearchContentSearch {}
            PowerSearchPresetFilters {}
            PowerSearchFullFeatured {}
        }
    }
}

fn choices(entries: &[(&str, &str)]) -> Vec<PowerSearchChoice> {
    entries
        .iter()
        .map(|&(value, label)| PowerSearchChoice {
            value: value.into(),
            label: label.into(),
        })
        .collect()
}

fn operator(key: &str, label: &str, kind: PowerSearchEditorKind) -> PowerSearchConfiguredOperator {
    PowerSearchConfiguredOperator {
        key: key.into(),
        label: PowerSearchOperatorLabel::Text(label.into()),
        kind,
    }
}

fn config(has_content_search: bool, is_full: bool) -> PowerSearchConfig {
    let status = choices(&[
        ("open", "Open"),
        ("in_progress", "In Progress"),
        ("closed", "Closed"),
    ]);
    let priority = choices(&[("p1", "High"), ("p2", "Medium"), ("p3", "Low")]);
    let mut fields = vec![
        PowerSearchConfiguredField {
            key: "title".into(),
            label: "Title".into(),
            default_operator: Some("contains".into()),
            operators: vec![
                operator("contains", "contains", PowerSearchEditorKind::String(None)),
                operator(
                    "not_contains",
                    "does not contain",
                    PowerSearchEditorKind::String(None),
                ),
            ],
        },
        PowerSearchConfiguredField {
            key: "status".into(),
            label: "Status".into(),
            default_operator: None,
            operators: if is_full {
                vec![
                    operator(
                        "is_any_of",
                        "is any of",
                        PowerSearchEditorKind::EnumList(status.clone()),
                    ),
                    operator(
                        "is_none_of",
                        "is none of",
                        PowerSearchEditorKind::EnumList(status),
                    ),
                ]
            } else {
                vec![operator("is", "is", PowerSearchEditorKind::Enum(status))]
            },
        },
        PowerSearchConfiguredField {
            key: "priority".into(),
            label: "Priority".into(),
            default_operator: None,
            operators: vec![operator("is", "is", PowerSearchEditorKind::Enum(priority))],
        },
    ];
    if is_full {
        fields.push(PowerSearchConfiguredField {
            key: "assignee".into(),
            label: "Assignee".into(),
            default_operator: None,
            operators: vec![operator(
                "is_any_of",
                "is any of",
                PowerSearchEditorKind::EntityList {
                    entities: [
                        ("1", "Alice Chen"),
                        ("2", "Bob Martinez"),
                        ("3", "Carol Johnson"),
                    ]
                    .into_iter()
                    .map(|(id, label)| PowerSearchEntity {
                        id: id.into(),
                        label: label.into(),
                        photo: None,
                    })
                    .collect(),
                    is_arbitrary_string_allowed: false,
                    render_item: None,
                },
            )],
        });
    }
    PowerSearchConfig {
        name: "IssueSearch".into(),
        fields,
        content_search_field_key: has_content_search.then(|| "title".into()),
    }
}

fn clause(field: &str, operator: &str, value: PowerSearchFilterValue) -> PowerSearchClause {
    PowerSearchClause {
        field: field.into(),
        operator: operator.into(),
        value,
        is_read_only: false,
    }
}

#[component]
fn PowerSearchShowcase() -> Element {
    let mut filters = use_signal(|| {
        vec![
            clause("status", "is", PowerSearchFilterValue::Enum("open".into())),
            clause(
                "title",
                "contains",
                PowerSearchFilterValue::String("dashboard".into()),
            ),
        ]
    });
    rsx! {
        h3 { "PowerSearch" }
        p { "Keep the popover on every device" }
        PowerSearchWithConfig { config: config(false, false), presentation: PowerSearchPresentation::Popover,
            filters: filters(), on_change: move |change: PowerSearchChange| filters.set(change.filters),
            placeholder: "Search by status, title...",
        }
    }
}

#[component]
fn PowerSearchContentSearch() -> Element {
    let mut filters = use_signal(Vec::new);
    rsx! {
        h3 { "PowerSearch — Content Search" }
        PowerSearchWithConfig { config: config(true, false), filters: filters(),
            on_change: move |change: PowerSearchChange| filters.set(change.filters),
            placeholder: "Type to search by title, or pick a field...",
        }
    }
}

#[component]
fn PowerSearchPresetFilters() -> Element {
    let mut filters = use_signal(|| {
        vec![
            clause("status", "is", PowerSearchFilterValue::Enum("open".into())),
            clause("priority", "is", PowerSearchFilterValue::Enum("p1".into())),
        ]
    });
    rsx! {
        h3 { "PowerSearch — Preset Filters" }
        PowerSearchWithConfig { config: config(false, false), filters: filters(),
            on_change: move |change: PowerSearchChange| filters.set(change.filters),
        }
    }
}

#[component]
fn PowerSearchFullFeatured() -> Element {
    let mut filters = use_signal(Vec::new);
    rsx! {
        h3 { "PowerSearch — Full Featured" }
        PowerSearchWithConfig { config: config(false, true), filters: filters(),
            on_change: move |change: PowerSearchChange| filters.set(change.filters),
            placeholder: "Search by status, title, priority or assignee...",
        }
    }
}
