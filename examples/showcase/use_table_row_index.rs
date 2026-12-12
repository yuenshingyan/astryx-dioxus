use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    UseTableRowIndexConfig, use_table_row_index,
};

#[component]
pub(super) fn TableRowIndexTable() -> Element {
    let row_index = use_table_row_index(UseTableRowIndexConfig::default());
    let data = TableData {
        header: Some(rsx! {
            TableHeader {
                TableRow {
                    TableHeaderCell { scope: TableCellScope::Column, style: "width:50%;min-width:120px", "Title" }
                    TableHeaderCell { scope: TableCellScope::Column, style: "width:50%;min-width:120px", "Artist" }
                    TableHeaderCell { scope: TableCellScope::Column, style: "width:90px;min-width:90px;text-align:end", "Plays" }
                }
            }
        }),
        rows: [
            ("t1", "Nightfall", "Ava Chen", 1820),
            ("t2", "Ember", "Liam Park", 942),
            ("t3", "Tidal", "Zoe Vega", 3310),
            ("t4", "Cinder", "Max Ross", 604),
            ("t5", "Halcyon", "Mia Cole", 2075),
        ]
        .into_iter()
        .map(|(id, title, artist, plays)| TableDataRow {
            id: id.to_owned(),
            cells: vec![
                rsx! { "{title}" },
                rsx! { "{artist}" },
                rsx! { span { style: "display:block;text-align:end", "{plays}" } },
            ],
        })
        .collect(),
        body_modifier: None,
    };
    rsx! {
        h3 { "useTableRowIndex — Numbered Rows" }
        // Use the pinned recipe's column widths so adjacent text doesn't wrap
        // under auto layout and stretch the index column's rows.
        Table {
            id: "table-row-index-tracks",
            label: "Tracks",
            style: "table-layout:fixed;min-width:378px",
            data,
            row_index,
            has_hover: true,
        }
    }
}
