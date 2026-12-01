use std::collections::HashSet;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    TableSelectAll, TableSelectItem, TableSelectionCallbacks, use_table_selection,
};

const USERS: [(&str, &str); 4] = [
    ("alice", "Alice"),
    ("bob", "Bob"),
    ("charlie", "Charlie"),
    ("summary", "Summary"),
];
const ACTIONABLE_IDS: [&str; 2] = ["alice", "bob"];

#[component]
pub(super) fn TableSelectionExamples() -> Element {
    rsx! {
        section { id: "table-selection-examples",
            h3 { "useTableSelection" }
            AccessiblePerRowCheckboxNames {}
            OptOutOfCheckedRowWash {}
        }
    }
}

#[component]
fn AccessiblePerRowCheckboxNames() -> Element {
    let selected = use_signal(|| HashSet::from(["charlie".to_owned()]));
    let mut has_wash = use_signal(|| true);
    let selected_ids = selected();
    let selected_count = selected_actionable_count(&selected_ids);
    let selection = use_table_selection(TableSelectionCallbacks {
        get_is_item_selected: Box::new(move |row| selected_ids.contains(&row.id)),
        on_select_item: Box::new(move |event| toggle_item(selected, event)),
        on_select_all: Box::new(move |event| select_all(selected, event)),
        get_is_all_selected: Box::new(move || selected_count == ACTIONABLE_IDS.len()),
        get_is_indeterminate: Some(Box::new(move || selected_count == 1)),
        get_is_item_selectable: Some(Box::new(|row| row.id != "summary")),
        get_is_item_enabled: Some(Box::new(|row| row.id != "charlie")),
        get_row_label: Some(Box::new(|row| {
            USERS
                .iter()
                .find(|(id, _)| *id == row.id)
                .map_or_else(|| row.id.clone(), |(_, name)| (*name).to_owned())
        })),
        has_row_highlight: (!has_wash()).then_some(false),
    });
    let data = use_hook(|| {
        users_table_data(USERS.iter().map(|&(id, name)| TableDataRow {
            id: id.to_owned(),
            cells: vec![rsx! { "{name}" }],
        }))
    });
    rsx! {
        section { id: "table-selection-named",
            h4 { "Accessible per-row checkbox names" }
            button { onclick: move |_| has_wash.toggle(), "Toggle selection wash" }
            Table { label: "Team member selection", data, selection }
        }
    }
}

#[component]
fn OptOutOfCheckedRowWash() -> Element {
    let selected = use_signal(HashSet::<String>::new);
    let mut open = use_signal(|| Some("alice"));
    let selection = use_table_selection(TableSelectionCallbacks {
        get_is_item_selected: Box::new(move |row| selected().contains(&row.id)),
        on_select_item: Box::new(move |event| toggle_item(selected, event)),
        on_select_all: Box::new(move |event| select_all(selected, event)),
        get_is_all_selected: Box::new(move || {
            selected_actionable_count(&selected()) == ACTIONABLE_IDS.len()
        }),
        get_is_indeterminate: None,
        get_is_item_selectable: None,
        get_is_item_enabled: None,
        get_row_label: None,
        has_row_highlight: Some(false),
    });
    let data = users_table_data(USERS[..2].iter().map(|&(id, name)| TableDataRow {
        id: id.to_owned(),
        cells: vec![rsx! {
            button { "data-detail-toggle": "", "aria-controls": "table-selection-detail", "aria-expanded": (open() == Some(id)).to_string(),
                onclick: move |_| {
                    let next = if *open.peek() == Some(id) { None } else { Some(id) };
                    open.set(next);
                },
                "{name} details"
            }
        }],
    }));
    rsx! {
        section { id: "table-selection-no-wash",
            h4 { "Opt out of the checked-row wash" }
            style { "#table-selection-no-wash tr:has(> td > [data-detail-toggle][aria-expanded='true']) {{ background-color: var(--color-background-muted); }}" }
            Table { label: "Team member details", data, selection }
            aside { id: "table-selection-detail", hidden: open().is_none(),
                if let Some((_, name)) = USERS.iter().find(|(id, _)| Some(*id) == open()) {
                    "Details for {name}"
                }
            }
        }
    }
}

fn users_table_data(rows: impl IntoIterator<Item = TableDataRow>) -> TableData {
    TableData {
        header: Some(rsx! {
            TableHeader { TableRow { TableHeaderCell { scope: TableCellScope::Column, "Name" } } }
        }),
        rows: rows.into_iter().collect(),
        body_modifier: None,
    }
}

fn selected_actionable_count(selected: &HashSet<String>) -> usize {
    ACTIONABLE_IDS
        .iter()
        .filter(|&&id| selected.contains(id))
        .count()
}

fn toggle_item(mut selected: Signal<HashSet<String>>, event: TableSelectItem<'_, TableDataRow>) {
    if event.is_selected {
        selected.write().insert(event.item.id.clone());
    } else {
        selected.write().remove(&event.item.id);
    }
}

fn select_all(mut selected: Signal<HashSet<String>>, event: TableSelectAll) {
    let mut selected = selected.write();
    for id in ACTIONABLE_IDS {
        if event.is_all_selected {
            selected.insert(id.to_owned());
        } else {
            selected.remove(id);
        }
    }
}
