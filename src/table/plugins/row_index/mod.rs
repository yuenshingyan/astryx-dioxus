mod use_table_row_index;

pub(in crate::table) use self::use_table_row_index::{
    PreparedRowIndex, RowIndexHeader, provide_row_index_header, render_row_index_header,
};
pub use self::use_table_row_index::{
    TableRowIndex, TableRowIndexKey, UseTableRowIndexConfig, use_table_row_index,
};
