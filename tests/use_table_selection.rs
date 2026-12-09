use std::collections::HashSet;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    TableSelectionCallbacks, TableSelectionIdKey, UseTableSelectionStateConfig,
    use_table_selection, use_table_selection_state,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn hidden_label_count(html: &str) -> usize {
    html.split("<label ")
        .skip(1)
        .filter(|label| {
            label
                .split_once('>')
                .is_some_and(|(attributes, _)| attributes.contains("data-label-hidden=\"true\""))
        })
        .count()
}

fn data() -> TableData {
    TableData {
        header: Some(rsx! { TableHeader { TableRow { TableHeaderCell { "Name" } } } }),
        rows: ["Alice", "Bob", "Charlie"]
            .into_iter()
            .map(|name| TableDataRow {
                id: name.to_owned(),
                cells: vec![rsx! { "{name}" }],
            })
            .collect(),
        body_modifier: None,
    }
}

fn controlled() -> Element {
    let selection = use_table_selection(TableSelectionCallbacks {
        get_is_item_selected: Box::new(|row| row.id == "Alice"),
        on_select_item: Box::new(|_| {}),
        on_select_all: Box::new(|_| {}),
        get_is_all_selected: Box::new(|| false),
        get_is_indeterminate: Some(Box::new(|| true)),
        get_is_item_selectable: Some(Box::new(|row| row.id != "Charlie")),
        get_is_item_enabled: Some(Box::new(|row| row.id != "Bob")),
        get_row_label: Some(Box::new(|row| row.id.clone())),
        has_row_highlight: None,
    });
    rsx! { Table { data: data(), selection } }
}

#[test]
fn selection_prepends_native_cells_and_renders_controlled_attributes() {
    let html = render(controlled);
    let header = html
        .split_once("<thead")
        .unwrap()
        .1
        .split_once("</thead>")
        .unwrap()
        .0;
    assert!(header.find("Select all rows").unwrap() < header.find(">Name</th>").unwrap());
    assert!(header.contains("aria-checked=\"mixed\""));
    let rows: Vec<_> = html
        .split_once("<tbody")
        .unwrap()
        .1
        .split("</tr>")
        .take(3)
        .collect();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|row| row.matches("<td").count() == 2));
    assert!(rows[0].contains("aria-selected=\"true\""));
    assert!(rows[0].contains("data-selected=\"selected\""));
    assert!(rows[0].contains("background-color:var(--color-accent-muted)"));
    assert!(rows[0].contains(">Select Alice</label>"));
    assert!(rows[1].contains(">Select Bob</label>"));
    for row in &rows[..2] {
        assert_eq!(hidden_label_count(row), 1);
        assert_eq!(row.matches("type=\"checkbox\"").count(), 1);
    }
    assert!(!html.contains(">Select row</label>"));
    assert!(rows[1].contains("aria-disabled=\"true\""));
    assert!(!rows[1].contains("aria-selected"));
    assert!(!rows[2].contains("<input"));
}

fn with_state_helper() -> Element {
    let data = data();
    let result = use_table_selection_state(UseTableSelectionStateConfig {
        data: &data.rows,
        id_key: TableSelectionIdKey::function(|row: &TableDataRow| row.id.clone()),
        selected_keys: HashSet::from(["Alice".to_owned()]),
        set_selected_keys: EventHandler::new(|_| {}),
        get_is_item_selectable: None,
        get_is_item_enabled: None,
    })
    .unwrap();
    let mut config = TableSelectionCallbacks::from(result.selection_config);
    config.has_row_highlight = Some(false);
    let selection = use_table_selection(config);
    rsx! {
        Table { data, selection }
        Table { selection,
            TableHeader { TableRow { TableHeaderCell { "Custom header" } } }
        }
    }
}

#[test]
fn state_helper_defaults_and_opt_out_preserve_selection_in_flat_data_only() {
    let html = render(with_state_helper);
    assert_eq!(html.matches(">Select row</label>").count(), 3);
    assert_eq!(hidden_label_count(&html), 4);
    assert_eq!(html.matches("type=\"checkbox\"").count(), 4);
    assert_eq!(html.matches("Select all rows").count(), 1);
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert!(!html.contains("aria-disabled=\"true\""));
    assert!(!html.contains("background-color:var(--color-accent-muted)"));
}
