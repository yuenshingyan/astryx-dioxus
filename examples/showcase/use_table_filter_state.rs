use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Table, TableBody, TableCell, TableCellScope, TableFilterState,
    TableFilterValue, TableHeader, TableHeaderCell, TableRow, TextInput, use_table_filter_state,
};

const NAME_KEY: &str = "name";
const MEMBERS: [(&str, &str); 2] = [("Alice Johnson", "Engineer"), ("Bob Smith", "Designer")];

#[component]
pub(super) fn TableFilterStateExamples() -> Element {
    rsx! {
        section { id: "table-filter-state-examples",
            h3 { "useTableFilterState — Managed Filters" }
            ManagedFilters { id: "table-filter-unseeded", label: "No initial filters" }
            ManagedFilters {
                id: "table-filter-seeded", label: "Seeded name filter",
                initial_state: TableFilterState::from([(
                    NAME_KEY.into(), TableFilterValue::Text("Alice".into()),
                )]),
            }
        }
    }
}

#[component]
fn ManagedFilters(
    id: &'static str,
    label: &'static str,
    initial_state: Option<TableFilterState>,
) -> Element {
    let state = use_table_filter_state(initial_state);
    let name = match state.filters.read().get(NAME_KEY) {
        Some(TableFilterValue::Text(value)) => value.clone(),
        _ => String::new(),
    };
    let query = name.to_lowercase();
    let visible_members = MEMBERS
        .into_iter()
        .filter(|(name, _)| name.to_lowercase().contains(&query));

    rsx! {
        div { id,
            h4 { "{label}" }
            TextInput {
                label: "Filter by name", value: name,
                on_change: move |value: String| {
                    let filter = (!value.is_empty()).then_some(TableFilterValue::Text(value));
                    state.on_filter_change.call((NAME_KEY.into(), filter));
                },
            }
            Button { label: "Clear filters", variant: ButtonVariant::Secondary,
                onclick: move |_| state.clear_all.call(()),
            }
            Table { label,
                TableHeader { TableRow {
                    TableHeaderCell { scope: TableCellScope::Column, "Name" }
                    TableHeaderCell { scope: TableCellScope::Column, "Role" }
                } }
                TableBody {
                    for (name, role) in visible_members {
                        TableRow { key: "{name}", TableCell { "{name}" } TableCell { "{role}" } }
                    }
                }
            }
        }
    }
}
