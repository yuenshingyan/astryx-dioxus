use std::collections::HashMap;

use dioxus::prelude::*;

/// A value stored for one column by the Table filtering plugin.
#[derive(Clone, Debug, PartialEq)]
pub enum TableFilterValue {
    /// Text, a single choice, or a date or time string.
    Text(String),
    /// A numeric filter value.
    Number(f64),
    /// A list of selected values.
    List(Vec<String>),
}

/// Current filter values keyed by column ID. An absent key means no filter.
pub type TableFilterState = HashMap<String, TableFilterValue>;

/// Reactive state and stable callbacks returned by [`use_table_filter_state`].
#[derive(Clone, Copy)]
pub struct UseTableFilterStateResult {
    /// Current filter map, readable by filtering consumers.
    pub filters: ReadSignal<TableFilterState>,
    /// Insert or replace a column's value, or remove that key with `None`.
    pub on_filter_change: Callback<(String, Option<TableFilterValue>)>,
    /// Remove every filter, including seeded values.
    pub clear_all: Callback<()>,
}

/// Owns a table's filter map. `initial_state` is read only on mount; `None`
/// starts with an empty map. Subsequent renders do not control the state.
///
/// The hook does not render controls or filter rows. Pass its map and change
/// callback to a filtering consumer; only `None` clears an individual key.
pub fn use_table_filter_state(
    initial_state: Option<TableFilterState>,
) -> UseTableFilterStateResult {
    let mut filters = use_signal(|| initial_state.unwrap_or_default());
    let on_filter_change = use_callback(move |(key, value)| {
        let mut filters = filters.write();
        if let Some(value) = value {
            filters.insert(key, value);
        } else {
            filters.remove(&key);
        }
    });
    let clear_all = use_callback(move |()| filters.write().clear());

    UseTableFilterStateResult {
        filters: filters.into(),
        on_filter_change,
        clear_all,
    }
}
