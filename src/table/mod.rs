#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
mod data;
mod plugins;
mod table_body;
mod table_cell;
mod table_footer;
mod table_header;
mod table_header_cell;
mod table_row;
mod table_selection_toolbar;

pub use component::{
    Table, TableDensity, TableDividers, TableProps, TableTextOverflow, TableVerticalAlign,
};
pub use data::{
    TableBodyModifier, TableColumn, TableData, TableDataRow, TableRowModel, TableSharedData,
};
pub use plugins::TablePlugins;
pub use plugins::column_resize::{
    TableColumnResize, TableColumnWidth, TableResizeColumn, TableResizeWidths,
    UseTableColumnResizeConfig, use_table_column_resize,
};
pub use plugins::column_settings::{
    ColumnSettingsOption, TableColumnSettings, TableColumnSettingsState,
    UseTableColumnSettingsConfig, UseTableColumnSettingsStateConfig, use_table_column_settings,
    use_table_column_settings_state,
};
pub use plugins::filtering::{
    TableFilterFieldRef, TableFilterState, TableFilterValue, TableFilterVariant,
    TableFilteringPlugin, UseTableFilterStateResult, UseTableFilteringConfig,
    use_table_filter_state, use_table_filtering,
};
pub use plugins::grouped_rows::{
    TableGroupedRows, UseTableGroupedRowsConfig, UseTableGroupedRowsResult, use_table_grouped_rows,
};
pub use plugins::infinite_scroll::{
    TableInfiniteScroll, TableLoadFailed, use_table_infinite_scroll,
};
pub use plugins::pagination::{
    TablePagination, TablePaginationAlign, TablePaginationPosition, TablePaginationTotal,
    TablePaginationVariant, UseTablePaginationConfig, use_table_pagination,
};
pub use plugins::row_index::{
    TableRowIndex, TableRowIndexKey, UseTableRowIndexConfig, use_table_row_index,
};
pub use plugins::row_status::{
    TableRowStatus, TableRowStatusColor, TableRowStatusGetter, TableRowStatusPlugin,
    TableSemanticRowStatus, UseTableRowStatusConfig, use_table_row_status,
};
pub use plugins::selection::{
    InvalidTableSelectionData, TableSelectAll, TableSelectItem, TableSelectItemCallback,
    TableSelectionCallbacks, TableSelectionIdKey, TableSelectionPlugin, TableSelectionPredicate,
    TableSelectionProperties, TableSelectionRowLabel, TableSelectionState, TableSelectionUpdate,
    UseTableSelectionConfig, UseTableSelectionStateConfig, UseTableSelectionStateResult,
    use_table_selection, use_table_selection_state,
};
pub use plugins::sortable::{
    TableSortComparator, TableSortDirection, TableSortEntry, TableSortHeaderCell,
    TableSortHeaderCellProps, TableSortOwnership, TableSortState, TableSortValue, TableSortable,
    UseTableSortableConfig, UseTableSortableStateConfig, UseTableSortableStateResult,
    use_table_sortable, use_table_sortable_state,
};
pub use plugins::sticky_columns::{
    TableStickyColumns, UseTableStickyColumnsConfig, use_table_sticky_columns,
};
pub use plugins::tree::{
    InvalidTableTreeData, TableTreeChildren, TableTreeData, TableTreeExpandAllControl,
    TableTreeExpandedIds, TableTreeExpansion, TableTreeIdKey, TableTreeIdProperties,
    TableTreeIndent, TableTreeOwnership, TableTreeRowMeta, TableTreeSiblingSorter,
    UseTableTreeDataConfig, UseTableTreeStateConfig, UseTableTreeStateResult, use_table_tree_data,
    use_table_tree_state,
};
pub use table_body::{TableBody, TableBodyProps};
pub use table_cell::{TableCell, TableCellProps, TableCellScope};
pub use table_footer::{TableFooter, TableFooterProps};
pub use table_header::{TableHeader, TableHeaderProps};
pub use table_header_cell::{TableHeaderCell, TableHeaderCellProps};
pub use table_row::{TableRow, TableRowProps};
pub use table_selection_toolbar::{
    TableSelectionSummary, TableSelectionToolbar, TableSelectionToolbarProps,
};
