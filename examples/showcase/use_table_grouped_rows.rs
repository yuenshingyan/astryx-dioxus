use std::collections::HashSet;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableHeader, TableHeaderCell, TableRow, UseTableGroupedRowsConfig,
    use_table_grouped_rows,
};

#[derive(PartialEq)]
struct Person {
    id: &'static str,
    name: &'static str,
    team: &'static str,
    role: &'static str,
}

const PEOPLE: [Person; 6] = [
    Person {
        id: "1",
        name: "Ava Chen",
        team: "Design Systems",
        role: "Staff Eng",
    },
    Person {
        id: "2",
        name: "Liam Park",
        team: "Design Systems",
        role: "Engineer",
    },
    Person {
        id: "3",
        name: "Zoe Vega",
        team: "Design Systems",
        role: "Manager",
    },
    Person {
        id: "4",
        name: "Max Ross",
        team: "Infra",
        role: "Senior Eng",
    },
    Person {
        id: "5",
        name: "Mia Cole",
        team: "Infra",
        role: "Engineer",
    },
    Person {
        id: "6",
        name: "Leo Nash",
        team: "Growth",
        role: "PM",
    },
];

#[component]
pub(super) fn TableGroupedRowsTable() -> Element {
    rsx! {
        h3 { "useTableGroupedRows — Collapsible Groups" }
        GroupedTable { id: "table-grouped-rows", rows: PEOPLE.iter().collect() }
        h3 { "Custom order and initially collapsed group" }
        div { style: "max-width:320px",
            GroupedTable { id: "table-grouped-custom", rows: PEOPLE.iter().collect(), is_custom: true }
        }
        PaginatedGroups {}
    }
}

#[component]
fn GroupedTable(
    id: &'static str,
    rows: Vec<&'static Person>,
    #[props(default)] is_custom: bool,
) -> Element {
    let mut collapsed_groups = use_signal(|| {
        if is_custom {
            HashSet::from(["Infra".to_owned()])
        } else {
            HashSet::new()
        }
    });
    let on_toggle_group = use_callback(move |key: String| {
        let mut collapsed_groups = collapsed_groups.write();
        if !collapsed_groups.remove(&key) {
            collapsed_groups.insert(key);
        }
    });
    let custom_header = |key: &str, count: usize, is_collapsed: bool| {
        let unit = if count == 1 { "person" } else { "people" };
        let state = if is_collapsed { " (hidden)" } else { "" };
        rsx! { span { strong { "{key}" } " — {count} {unit}{state}" } }
    };
    let group_order = ["Growth".to_owned(), "Infra".to_owned()];
    let mut grouped = use_table_grouped_rows(UseTableGroupedRowsConfig {
        data: &rows,
        columns: &[
            &|person| rsx! { "{person.name}" },
            &|person| rsx! { "{person.role}" },
        ],
        group_by: &|person| person.team.to_owned(),
        collapsed_groups: &collapsed_groups.read(),
        on_toggle_group,
        render_group_header: if is_custom {
            Some(&custom_header)
        } else {
            None
        },
        get_row_key: Some(&|person| person.id.to_owned()),
        group_order: if is_custom { &group_order } else { &[] },
    });
    grouped.data.header = Some(rsx! {
        TableHeader {
            TableRow {
                TableHeaderCell { scope: TableCellScope::Column, "Name" }
                TableHeaderCell { scope: TableCellScope::Column, style: "width:140px", "Role" }
            }
        }
    });
    rsx! {
        Table { id, data: grouped.data, grouped: grouped.plugin, has_hover: true,
            style: is_custom.then(|| "min-width:640px".to_owned()),
        }
    }
}

#[component]
fn PaginatedGroups() -> Element {
    let mut loaded = use_signal(|| 1);
    let mut should_complete_section = use_signal(|| false);
    let mut ordered: Vec<_> = PEOPLE
        .iter()
        .filter(|person| person.role != "Manager")
        .collect();
    ordered.sort_by(|a, b| a.team.cmp(b.team).then_with(|| b.name.cmp(a.name)));
    let mut cut = loaded().min(ordered.len());
    if should_complete_section() && cut > 0 && cut < ordered.len() {
        let last_team = ordered[cut - 1].team;
        cut += ordered[cut..]
            .iter()
            .take_while(|person| person.team == last_team)
            .count();
    }
    rsx! {
        h3 { "Grouped pagination" }
        p { "Managers are filtered out. Results are sorted by team, then by name descending." }
        label {
            input { r#type: "checkbox", checked: should_complete_section(),
                onchange: move |event| {
                    should_complete_section.set(event.checked());
                    // Keep the mode comparison at the first cut.
                    loaded.set(1);
                },
            }
            "Finish the last section before stopping"
        }
        button { r#type: "button", id: "table-grouped-load", disabled: cut >= ordered.len(),
            onclick: move |_| loaded.set(cut + 1),
            "Load more grouped rows"
        }
        GroupedTable { id: "table-grouped-pagination", rows: ordered[..cut].to_vec() }
    }
}
