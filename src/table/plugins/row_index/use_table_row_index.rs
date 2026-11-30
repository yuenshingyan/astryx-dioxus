use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::ptr::from_ref;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::table::{TableCell, TableCellScope, TableDataRow, TableHeaderCell};

/// Extracts a unique string for a row. Keep the same `Rc` across renders when
/// the extraction rule has not changed, for example with `use_hook`.
pub type TableRowIndexKey = Rc<dyn Fn(&TableDataRow) -> String>;

/// Content and ordering for the row-number column.
#[derive(Clone, Default)]
pub struct UseTableRowIndexConfig {
    /// The source order for numbering. Omit it to follow the Table's display
    /// order. Keep this shared slice while its ordering is unchanged.
    pub data: Option<Rc<[Rc<TableDataRow>]>>,
    /// Match by unique string instead of shared row identity when `data` is set.
    /// Reference matching requires passing the same rows to Table via `shared_data`.
    pub get_row_key: Option<TableRowIndexKey>,
    /// Header content; defaults to `#`.
    pub label: Option<Element>,
    /// First row number. Defaults to `1`; non-finite values also use that default.
    pub start_from: Option<f64>,
}

/// Prepends a row-number column when passed as the `row_index` prop of a data-mode Table.
#[derive(Clone)]
pub struct TableRowIndex(Rc<Numbering>);

impl PartialEq for TableRowIndex {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

struct Numbering {
    config: UseTableRowIndexConfig,
    lookup: OnceCell<Lookup>,
}

enum Lookup {
    References(HashMap<*const TableDataRow, usize>),
    Keys(HashMap<String, usize>),
}

/// Builds a memoized row-number plugin. Reuse the source slice and key extractor
/// allocations to preserve plugin identity across renders.
pub fn use_table_row_index(mut config: UseTableRowIndexConfig) -> TableRowIndex {
    config.start_from = config.start_from.filter(|value| value.is_finite());
    let cache = use_hook(|| Rc::new(RefCell::new(None::<TableRowIndex>)));
    let mut cached = cache.borrow_mut();
    if let Some(plugin) = cached.as_ref().filter(|plugin| {
        let previous = &plugin.0.config;
        same_allocation(&previous.data, &config.data)
            && (config.data.is_none()
                || same_allocation(&previous.get_row_key, &config.get_row_key))
            && previous.label == config.label
            && previous.start_from == config.start_from
    }) {
        return plugin.clone();
    }
    let plugin = TableRowIndex(Rc::new(Numbering {
        config,
        lookup: OnceCell::new(),
    }));
    *cached = Some(plugin.clone());
    plugin
}

fn same_allocation<T: ?Sized>(left: &Option<Rc<T>>, right: &Option<Rc<T>>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => Rc::ptr_eq(left, right),
        (None, None) => true,
        _ => false,
    }
}

impl TableRowIndex {
    pub(in crate::table) fn prepare<'a>(
        &self,
        rows: impl Iterator<Item = &'a TableDataRow>,
    ) -> PreparedRowIndex {
        let Numbering { config, lookup } = &*self.0;
        let lookup = config.data.as_ref().map(|source| {
            lookup.get_or_init(|| match &config.get_row_key {
                Some(get_key) => Lookup::Keys(
                    source
                        .iter()
                        .enumerate()
                        .map(|(index, row)| (get_key(row), index))
                        .collect(),
                ),
                None => Lookup::References(
                    source
                        .iter()
                        .enumerate()
                        .map(|(index, row)| (Rc::as_ptr(row), index))
                        .collect(),
                ),
            })
        });
        let start_from = config.start_from.unwrap_or(1.0);
        let numbers = rows
            .enumerate()
            .map(|(logical_index, row)| {
                let index = match lookup {
                    None => Some(logical_index),
                    Some(Lookup::References(positions)) => positions.get(&from_ref(row)).copied(),
                    Some(Lookup::Keys(positions)) => config
                        .get_row_key
                        .as_ref()
                        .and_then(|get_key| positions.get(&get_key(row)).copied()),
                }?;
                Some(start_from + index as f64)
            })
            .collect();
        PreparedRowIndex {
            label: config.label.clone().unwrap_or_else(|| rsx! { "#" }),
            numbers,
        }
    }
}

pub(in crate::table) struct PreparedRowIndex {
    label: Element,
    numbers: Vec<Option<f64>>,
}

impl PreparedRowIndex {
    pub(in crate::table) fn cell(&self, index: usize) -> Element {
        let number = self.numbers.get(index).copied().flatten();
        rsx! {
            TableCell { class: "astryx-table-row-index",
                if let Some(number) = number {
                    span { class: "astryx-table-row-index__number", "{number}" }
                }
            }
        }
    }

    pub(in crate::table) fn label(&self) -> Element {
        self.label.clone()
    }
}

#[derive(Clone, Copy)]
struct RowIndexHeaderContext(Signal<Option<Element>>);

pub(in crate::table) fn provide_row_index_header(label: Option<Element>) {
    let mut context = use_context_provider(|| RowIndexHeaderContext(Signal::new(label.clone())));
    if *context.0.peek() != label {
        context.0.set(label);
    }
}

#[component]
pub(in crate::table) fn RowIndexHeader(label: Element, children: Element) -> Element {
    provide_row_index_header(Some(label));
    children
}

pub(in crate::table) fn render_row_index_header() -> Element {
    let label = try_consume_context::<RowIndexHeaderContext>().and_then(|context| (context.0)());
    rsx! {
        if let Some(label) = label {
            TableHeaderCell { class: "astryx-table-row-index", scope: TableCellScope::Column, {label} }
        }
    }
}
