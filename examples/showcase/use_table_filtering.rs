use dioxus::prelude::*;

use astryx_dioxus::{
    Button, PowerSearchChoice, PowerSearchConfig, PowerSearchConfiguredField,
    PowerSearchConfiguredOperator, PowerSearchEditorKind, PowerSearchNumberOptions,
    PowerSearchOperatorLabel, Table, TableColumn, TableData, TableDataRow, TableFilterFieldRef,
    TableFilterState, TableFilterValue, TableFilterVariant, UseTableFilteringConfig,
    use_table_filter_state, use_table_filtering,
};

const MEMBERS: [(&str, &str, &str, &str, u32); 2] = [
    ("Alice", "Active", "Design", "2024-02-29", 0),
    ("Bob", "Invited", "Engineering", "2024-03-01", 4),
];

#[component]
pub(super) fn TableFilteringExamples() -> Element {
    rsx! {
        h3 { "useTableFiltering — Column filters" }
        FilteringTable { id: "filtering-popover", label: "Popover filters" }
        FilteringTable { id: "filtering-inline", label: "Inline filters", variant: TableFilterVariant::Inline }
        FilteringTable { id: "filtering-compact", label: "Compact filters", variant: TableFilterVariant::InlineCompact }
    }
}

#[component]
fn FilteringTable(
    id: String,
    label: String,
    #[props(default)] variant: TableFilterVariant,
) -> Element {
    let state = use_table_filter_state(None);
    let choices = |labels: &[&str]| {
        labels
            .iter()
            .map(|label| PowerSearchChoice {
                value: (*label).into(),
                label: (*label).into(),
            })
            .collect()
    };
    let fields = [
        ("name", "Name", PowerSearchEditorKind::String(None)),
        (
            "status",
            "Status",
            PowerSearchEditorKind::Enum(choices(&["Active", "Invited"])),
        ),
        (
            "team",
            "Team",
            PowerSearchEditorKind::EnumList(choices(&["Design", "Engineering"])),
        ),
        (
            "joined",
            "Joined",
            PowerSearchEditorKind::DateAbsolute {
                is_date_only: Some(true),
            },
        ),
        (
            "score",
            "Score",
            PowerSearchEditorKind::Integer(PowerSearchNumberOptions {
                min: Some(0),
                max: Some(10),
                units: None,
            }),
        ),
    ];
    let column_fields = fields
        .iter()
        .map(|(key, _, _)| {
            (
                (*key).into(),
                TableFilterFieldRef {
                    field: format!("member-{key}"),
                    operator: None,
                },
            )
        })
        .collect();
    let columns = fields
        .iter()
        .map(|(key, label, _)| TableColumn {
            key: (*key).into(),
            header: rsx! { "{label}" },
        })
        .chain([TableColumn {
            key: "id".into(),
            header: rsx! { "ID" },
        }])
        .collect();
    let search_config = PowerSearchConfig {
        name: "Members".into(),
        content_search_field_key: None,
        fields: fields
            .into_iter()
            .map(|(key, label, kind)| PowerSearchConfiguredField {
                key: format!("member-{key}"),
                label: label.into(),
                default_operator: None,
                operators: vec![PowerSearchConfiguredOperator {
                    key: "match".into(),
                    label: PowerSearchOperatorLabel::Text("Matches".into()),
                    kind,
                }],
            })
            .collect(),
    };
    let plugin = use_table_filtering(UseTableFilteringConfig {
        columns: column_fields,
        filters: state.filters,
        on_filter_change: state.on_filter_change,
        variant,
        search_config,
    });
    let current = state.filters.read();
    let summary = summarize(&current);
    let matches = |key: &str, predicate: &dyn Fn(&TableFilterValue) -> bool| {
        current.get(key).is_none_or(predicate)
    };
    let rows = MEMBERS.iter().enumerate().filter(|(_, (name, status, team, joined, score))| {
        matches("name", &|value| matches!(value, TableFilterValue::Text(text) if name.to_lowercase().contains(&text.to_lowercase())))
            && matches("status", &|value| matches!(value, TableFilterValue::Text(text) if text == status))
            && matches("team", &|value| matches!(value, TableFilterValue::List(values) if values.iter().any(|value| value == team)))
            && matches("joined", &|value| matches!(value, TableFilterValue::Text(text) if text == joined))
            && matches("score", &|value| matches!(value, TableFilterValue::Number(value) if *value == f64::from(*score)))
    }).map(|(index, (name, status, team, joined, score))| TableDataRow {
        id: index.to_string(), cells: vec![rsx! { "{name}" }, rsx! { "{status}" }, rsx! { "{team}" },
            rsx! { "{joined}" }, rsx! { "{score}" }, rsx! { "{index + 1}" }],
    }).collect();
    rsx! {
        section { id, aria_label: label.clone(),
            Table { label: label.clone(), columns, data: TableData { rows, ..Default::default() }, filtering: plugin }
            output { "{summary}" }
            Button { label: "Set name to Alice", onclick: move |_| state.on_filter_change.call(("name".into(), Some(TableFilterValue::Text("Alice".into())))) }
            Button { label: "Clear all filters", onclick: move |_| state.clear_all.call(()) }
        }
    }
}

fn summarize(filters: &TableFilterState) -> String {
    let mut entries = filters
        .iter()
        .map(|(key, value)| {
            let value = match value {
                TableFilterValue::Text(text) => text.clone(),
                TableFilterValue::Number(number) => number.to_string(),
                TableFilterValue::List(values) => values.join(", "),
            };
            format!("{key}: {value}")
        })
        .collect::<Vec<_>>();
    entries.sort_unstable();
    if entries.is_empty() {
        "No filters".into()
    } else {
        entries.join("; ")
    }
}
