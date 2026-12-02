use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableBody, TableCell, TableCellScope, TableColumn, TableData, TableDataRow, TableFooter,
    TableHeader, TableHeaderCell, TableRow,
};

#[component]
pub(super) fn TableHeaderExamples() -> Element {
    rsx! {
        section { id: "table-header-examples", "data-astryx-theme": "neutral",
            h2 { "TableHeader" }
            Table { label: "Project status",
                TableHeader { id: "project-table-header",
                    style: "--project-header-fill:var(--color-background-muted)",
                    background_color: "var(--project-header-fill)",
                    TableRow {
                        TableHeaderCell { scope: TableCellScope::Column, "Project" }
                        TableHeaderCell { scope: TableCellScope::Column, "Status" }
                    }
                }
                TableBody {
                    TableRow { TableCell { "Documentation" } TableCell { "In review" } }
                }
            }
            Table { id: "generated-project-table", label: "Project status from data",
                columns: vec![
                    TableColumn { key: "project".into(), header: rsx! { "Project" } },
                    TableColumn { key: "status".into(), header: rsx! { "Status" } },
                ],
                data: TableData {
                    rows: vec![TableDataRow {
                        id: "docs".into(),
                        cells: vec![rsx! { "Documentation" }, rsx! { "In review" }],
                    }],
                    ..TableData::default()
                },
            }
        }
        section { id: "table-footer-examples", "data-astryx-theme": "neutral",
            h2 { "TableBody and TableFooter" }
            table { style: "border-spacing:0;text-align:start",
                caption { "Project hours" }
                TableHeader {
                    TableRow { th { scope: "col", "Project" } TableHeaderCell { id: "project-hours-column", scope: TableCellScope::Column, "Hours" } }
                }
                TableBody { id: "project-table-body",
                    style: "--project-body-fill:var(--color-background-muted)",
                    background_color: "var(--project-body-fill)",
                    TableRow { id: "project-hours-row", TableHeaderCell { id: "project-docs-row", scope: TableCellScope::Row, "Documentation" } TableCell { id: "project-hours-cell", headers: "project-docs-row project-hours-column", "8" } }
                    TableRow { th { scope: "row", "Review" } TableCell { "4" } }
                }
                TableFooter { id: "project-table-footer",
                    TableRow { th { scope: "row", "Total" } td { "12" } }
                }
            }
        }
    }
}
