pub(super) mod column_resize;
pub(super) mod column_settings;
pub(super) mod filtering;
pub(super) mod grouped_rows;
pub(super) mod infinite_scroll;
pub(super) mod pagination;
pub(super) mod row_index;
pub(super) mod row_status;
pub(super) mod selection;
pub(super) mod sortable;
pub(super) mod sticky_columns;
pub(super) mod tree;

use self::infinite_scroll::TableInfiniteScroll;

/// Opt-in Table behavior. Plugins never own the application's rows.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct TablePlugins {
    /// Incremental loading for a flat data-mode Table.
    pub infinite_scroll: Option<TableInfiniteScroll>,
}
