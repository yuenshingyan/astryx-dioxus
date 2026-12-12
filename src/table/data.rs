use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;

use super::plugins::grouped_rows::TableGroupedRows;
use super::plugins::row_index::{PreparedRowIndex, RowIndexHeader};
use super::plugins::row_status::{RowStatusHeader, TableRowStatusPlugin};
use super::plugins::selection::{SelectionHeader, SelectionRow, TableSelectionPlugin};
use super::plugins::tree::PreparedTree;
use super::{TableBody, TableCell, TableCellScope, TableHeader, TableHeaderCell, TableRow};

/// The row structure a body modifier produces, used to admit flat-only plugins.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TableRowModel {
    /// One native row per data item in source order.
    Flat,
    /// A tree of hierarchical rows.
    Tree,
    /// Rows interspersed with group headers.
    Grouped,
    /// Rows with additional detail rows.
    Detail,
    /// An application-specific row structure.
    Custom,
}

/// A caller-owned transformation of the generated Table body.
#[derive(Clone, PartialEq)]
pub struct TableBodyModifier {
    /// Declare `Flat` to compose with flat-only plugins. Undeclared models are not admitted.
    pub row_model: Option<TableRowModel>,
    /// Receives the generated native body and returns its replacement.
    pub render: Callback<Element, Element>,
}

/// A data item with a stable identifier and ordered cell contents.
#[derive(Clone, PartialEq)]
pub struct TableDataRow {
    /// Use a unique, nonblank identifier that survives appends and reordering.
    pub id: String,
    /// Contents for this row's native data cells.
    pub cells: Vec<Element>,
}

/// A column in a positional data-mode table.
#[derive(Clone, PartialEq)]
pub struct TableColumn {
    /// A stable, nonblank identifier unique within the table, also used by keyed
    /// header plugins. A blank key or a repeat after its first use is not exposed.
    pub key: String,
    /// Contents of the generated column header cell.
    pub header: Element,
}

/// Table data mode: Table owns native section, row, and cell construction.
#[derive(Clone, Default, PartialEq)]
pub struct TableData {
    /// Optional native header section overriding the column-generated header.
    pub header: Option<Element>,
    /// Accumulated rows in display order.
    pub rows: Vec<TableDataRow>,
    /// Optional body transformation and its row-model declaration.
    pub body_modifier: Option<TableBodyModifier>,
}

/// Data mode for callers that share row identities with an alternate numbering order.
#[derive(Clone, Default)]
pub struct TableSharedData {
    /// Optional native header section overriding the column-generated header.
    pub header: Option<Element>,
    /// Shared rows in display order. Cloning an `Rc` preserves row identity.
    pub rows: Vec<Rc<TableDataRow>>,
    /// Optional body transformation and its row-model declaration.
    pub body_modifier: Option<TableBodyModifier>,
}

impl PartialEq for TableSharedData {
    fn eq(&self, other: &Self) -> bool {
        self.header == other.header
            && self.body_modifier == other.body_modifier
            && self.rows.len() == other.rows.len()
            && self
                .rows
                .iter()
                .zip(&other.rows)
                .all(|(left, right)| Rc::ptr_eq(left, right))
    }
}

impl TableSharedData {
    pub(super) fn into_owned(self) -> TableData {
        TableData {
            header: self.header,
            rows: self.rows.into_iter().map(Rc::unwrap_or_clone).collect(),
            body_modifier: self.body_modifier,
        }
    }
}

impl TableData {
    pub(super) fn is_flat(&self) -> bool {
        self.body_modifier
            .as_ref()
            .is_none_or(|modifier| modifier.row_model == Some(TableRowModel::Flat))
    }

    pub(super) fn into_sections(
        self,
        columns: Vec<TableColumn>,
        mut tree: Option<PreparedTree<'_>>,
        row_index: Option<PreparedRowIndex>,
        row_status: Option<&TableRowStatusPlugin>,
        grouped: Option<&TableGroupedRows>,
        selection: Option<TableSelectionPlugin>,
    ) -> Element {
        let selection = selection.filter(|_| grouped.is_none() && self.is_flat());
        let header = self.header.or_else(|| generate_header(columns));
        let header = header.map(|header| {
            let header = match &row_index {
                Some(row_index) => rsx! { RowIndexHeader { label: row_index.label(), {header} } },
                None => header,
            };
            let header = if row_status.is_some() {
                rsx! { RowStatusHeader { {header} } }
            } else {
                header
            };
            match selection {
                Some(selection) => rsx! { SelectionHeader { selection, {header} } },
                None => header,
            }
        });
        let mut ids = HashSet::with_capacity(self.rows.len());
        let rows = self.rows.into_iter().enumerate().map(|(index, mut row)| {
            let key = if row.id.trim().is_empty() || !ids.insert(row.id.clone()) {
                format!("index:{index}")
            } else {
                format!("id:{}", row.id)
            };
            let status_cell = row_status.map(|plugin| plugin.cell(&row));
            // Selection queries and callbacks receive the caller's original cells, not
            // the tree decoration. Its utility cell is prepended after decoration.
            let selection_row = selection.map(|plugin| (plugin, Rc::new(row.clone())));
            let tree_row = tree
                .as_mut()
                .and_then(|tree| tree.decorate(index, &mut row));
            let index_cell = row_index.as_ref().map(|row_index| row_index.cell(index));
            let cells = rsx! {
                {status_cell}
                {index_cell}
                for (index, cell) in row.cells.into_iter().enumerate() {
                    TableCell { key: "{index}", {cell} }
                }
            };
            if let Some((selection, item)) = selection_row {
                rsx! { SelectionRow { key: "{key}", selection, item, tree_row, {cells} } }
            } else if let Some(tree_row) = tree_row {
                tree_row.render(key, cells, Vec::new())
            } else {
                rsx! { TableRow { key: "{key}", {cells} } }
            }
        });
        let body = match grouped {
            Some(plugin) => {
                let rows = plugin
                    .with_headers(rows, usize::from(row_status.is_some()))
                    .into_iter();
                rsx! { TableBody { {rows} } }
            }
            None => rsx! { TableBody { {rows} } },
        };
        let body = match self.body_modifier {
            Some(modifier) => modifier.render.call(body),
            None => body,
        };
        rsx! { {header} {body} }
    }
}

fn generate_header(columns: Vec<TableColumn>) -> Option<Element> {
    if columns.is_empty() {
        return None;
    }

    let mut keys = HashSet::with_capacity(columns.len());
    let headers = columns.into_iter().enumerate().map(|(index, column)| {
        let column_key = (!column.key.trim().is_empty() && keys.insert(column.key.clone()))
            .then_some(column.key);
        let key = match &column_key {
            Some(key) => format!("key:{key}"),
            None => format!("index:{index}"),
        };
        rsx! {
            TableHeaderCell {
                key: "{key}",
                scope: TableCellScope::Column,
                "data-column-key": column_key,
                {column.header}
            }
        }
    });
    Some(rsx! { TableHeader { TableRow { {headers} } } })
}
