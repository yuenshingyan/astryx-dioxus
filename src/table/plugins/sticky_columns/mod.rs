#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
use dioxus::prelude::*;

/// Optional keys delimiting contiguous runs of pinned Table columns.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct UseTableStickyColumnsConfig {
    /// Pin through the furthest matching column, inclusive, from inline-start.
    pub start_keys: Vec<String>,
    /// Pin from the earliest matching column, inclusive, through inline-end.
    pub end_keys: Vec<String>,
}

/// Sticky column configuration for the `sticky_columns` prop on `Table`.
#[derive(Clone, PartialEq, Eq)]
pub struct TableStickyColumns(UseTableStickyColumnsConfig);

/// Pin contiguous runs against the Table's own scroll viewport.
///
/// Set `data-column-key` on `TableHeaderCell`s in a full, unmerged header row
/// and pass the returned configuration to `Table::sticky_columns`. Body cells
/// follow the header's order. Unknown keys are ignored; start wins overlaps.
/// The default config pins nothing. Offsets use each table's rendered widths.
pub fn use_table_sticky_columns(config: UseTableStickyColumnsConfig) -> TableStickyColumns {
    TableStickyColumns(config)
}

#[cfg(target_arch = "wasm32")]
pub(in crate::table) fn use_sticky_columns_controller(
    viewport_id: String,
    plugin: Option<TableStickyColumns>,
) -> EventHandler<MountedEvent> {
    browser::use_mount(viewport_id, plugin)
}
