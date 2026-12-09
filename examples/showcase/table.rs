#[path = "use_table_column_resize.rs"]
mod use_table_column_resize;
#[path = "use_table_column_settings.rs"]
mod use_table_column_settings;
#[path = "use_table_column_settings_state.rs"]
mod use_table_column_settings_state;
#[path = "use_table_filter_state.rs"]
mod use_table_filter_state;
#[path = "use_table_filtering.rs"]
mod use_table_filtering;
#[path = "use_table_grouped_rows.rs"]
mod use_table_grouped_rows;
#[path = "use_table_infinite_scroll.rs"]
mod use_table_infinite_scroll;
#[path = "use_table_pagination.rs"]
mod use_table_pagination;
#[path = "use_table_row_index.rs"]
mod use_table_row_index;
#[path = "use_table_row_status.rs"]
mod use_table_row_status;
#[path = "use_table_selection.rs"]
mod use_table_selection;
#[path = "use_table_sortable_state.rs"]
mod use_table_sortable_state;
#[path = "use_table_sticky_columns.rs"]
mod use_table_sticky_columns;
#[path = "use_table_tree_data.rs"]
mod use_table_tree_data;
#[path = "use_table_tree_state.rs"]
mod use_table_tree_state;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableBody, TableCell, TableCellScope, TableDensity, TableDividers, TableHeader,
    TableHeaderCell, TableRow,
};

use self::use_table_column_resize::ColumnResizeHookUsage;
use self::use_table_column_settings::TableColumnSettingsTable;
use self::use_table_column_settings_state::ColumnVisibilityPicker;
use self::use_table_filter_state::TableFilterStateExamples;
use self::use_table_filtering::TableFilteringExamples;
use self::use_table_grouped_rows::TableGroupedRowsTable;
use self::use_table_infinite_scroll::{InfiniteScrollHookUsage, InfiniteScrollRecovery};
use self::use_table_pagination::TablePaginationExamples;
use self::use_table_row_index::TableRowIndexTable;
use self::use_table_row_status::TableRowStatusTable;
use self::use_table_selection::TableSelectionExamples;
use self::use_table_sortable_state::{LocaleSortableExample, MultiSortOrders};
use self::use_table_sticky_columns::StickyColumnsHookUsage;
use self::use_table_tree_data::FileTreeWithExpandableFolders;
use self::use_table_tree_state::TableTreeTable;

#[component]
pub(super) fn TableExamples() -> Element {
    rsx! {
        section { id: "table-examples", "data-astryx-theme": "neutral",
            h2 { "Table" }
            h3 { "Showcase" }
            Table { label: "Team members", has_hover: true,
                TableHeader {
                    TableRow {
                        for heading in ["Name", "Email", "Role", "Age"] {
                            TableHeaderCell { key: "{heading}", scope: TableCellScope::Column, "{heading}" }
                        }
                    }
                }
                TableBody {
                    for (name, email, role, age) in [("Alice Johnson", "alice@example.com", "Engineer", 30), ("Bob Smith", "bob@example.com", "Designer", 25), ("Charlie Brown", "charlie@example.com", "PM", 35)] {
                        TableRow { key: "{name}", TableCell { "{name}" } TableCell { "{email}" } TableCell { "{role}" } TableCell { "{age}" } }
                    }
                }
            }
            h3 { id: "quarterly-heading", "Grid dividers" }
            div { style: "max-width:320px",
                Table { id: "quarterly-table", labelled_by: "quarterly-heading", density: TableDensity::Compact, dividers: TableDividers::Grid, style: "min-width:480px",
                    TableHeader {
                        TableRow {
                            for heading in ["Metric", "Q1", "Q2", "Q3", "Q4"] {
                                TableHeaderCell { key: "{heading}", scope: TableCellScope::Column, "{heading}" }
                            }
                        }
                    }
                    TableBody {
                        for values in [["Revenue", "$1.2M", "$1.4M", "$1.3M", "$1.8M"], ["Users", "12,400", "14,200", "15,800", "18,100"], ["Retention", "82%", "85%", "84%", "88%"], ["NPS", "42", "45", "48", "51"], ["CSAT", "4.2", "4.3", "4.5", "4.6"]] {
                            TableRow { key: "{values[0]}",
                                for (index, value) in values.into_iter().enumerate() {
                                    TableCell { key: "{index}", style: (index > 0).then_some("text-align:end".to_owned()), "{value}" }
                                }
                            }
                        }
                    }
                }
            }
            ColumnResizeHookUsage {}
            StickyColumnsHookUsage {}
            TableColumnSettingsTable {}
            ColumnVisibilityPicker {}
            InfiniteScrollHookUsage {}
            InfiniteScrollRecovery {}
            TablePaginationExamples {}
            FileTreeWithExpandableFolders {}
            TableTreeTable {}
            TableGroupedRowsTable {}
            TableFilterStateExamples {}
            TableFilteringExamples {}
            TableRowIndexTable {}
            TableRowStatusTable {}
            TableSelectionExamples {}
            MultiSortOrders {}
            LocaleSortableExample {}
        }
    }
}
