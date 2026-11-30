use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

use super::collator::NumericCollator;
use super::{TableSortDirection, TableSortEntry, TableSortState, UseTableSortableConfig};
use crate::i18n::use_locale;

/// A row's default sort value for a key. Rust callers expose fields explicitly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TableSortValue<'a> {
    /// Numeric comparison when both values are numbers. NaN is treated as missing.
    Number(f64),
    /// Text or a caller's string representation of another value.
    Text(&'a str),
    /// A null or absent field.
    Missing,
}

impl TableSortValue<'_> {
    fn is_missing(self) -> bool {
        matches!(self, Self::Missing) || matches!(self, Self::Number(value) if value.is_nan())
    }

    fn as_text(&self) -> Cow<'_, str> {
        match self {
            Self::Text(value) => Cow::Borrowed(value),
            Self::Number(value) => Cow::Owned(value.to_string()),
            Self::Missing => Cow::Borrowed(""),
        }
    }
}

/// Ascending comparator for one key. The hook reverses the order for descending.
pub type TableSortComparator<T> = Rc<dyn Fn(&T, &T) -> Ordering>;

/// Choose who owns the sort state. Controlled mode requires a change handler.
#[derive(Clone)]
pub enum TableSortOwnership {
    /// Manage sort locally, starting with the configured sort on mount.
    Uncontrolled {
        /// Initial sort; empty starts in input row order.
        default_sort: TableSortState,
    },
    /// Use the caller's sort instead of any local state or defaults.
    Controlled {
        /// The current sort to display and apply to the rows.
        sort: TableSortState,
        /// Called with the next requested sort. Only the caller can apply it.
        on_sort_change: EventHandler<TableSortState>,
    },
}

impl Default for TableSortOwnership {
    fn default() -> Self {
        Self::Uncontrolled {
            default_sort: Vec::new(),
        }
    }
}

/// Inputs for sorting a complete in-memory data set.
pub struct UseTableSortableStateConfig<T> {
    /// Full, immutable data set. Reuse the shared allocation until the data changes.
    pub data: Rc<[T]>,
    /// Expose each column or derived key. Return `Missing` for absent values.
    pub value: for<'a> fn(&'a T, &str) -> TableSortValue<'a>,
    /// Local or caller-controlled state. Defaults to unsorted local state.
    pub ownership: TableSortOwnership,
    /// Optional ascending row comparators. Comparators override the default comparison
    /// (including missing-value handling) for their keys and must define a total order.
    pub comparators: HashMap<String, TableSortComparator<T>>,
    /// Whether the third activation clears a sort. Defaults to `true`.
    pub allow_unsorted_state: bool,
    /// Whether Shift adds or steps tiebreakers. Defaults to `false`.
    pub is_multi_sort_enabled: bool,
}

impl<T> UseTableSortableStateConfig<T> {
    /// Use default local sorting with a typed row accessor.
    pub fn new(data: Rc<[T]>, value: for<'a> fn(&'a T, &str) -> TableSortValue<'a>) -> Self {
        Self {
            data,
            value,
            ownership: TableSortOwnership::default(),
            comparators: HashMap::new(),
            allow_unsorted_state: true,
            is_multi_sort_enabled: false,
        }
    }
}

/// Sorted data and the matching header behavior config.
pub struct UseTableSortableStateResult<T> {
    /// Stable sorted copy; when unsorted this shares the original allocation.
    pub sorted_data: Rc<[T]>,
    /// Current ordered sort state.
    pub sort: TableSortState,
    /// Pass to `use_table_sortable` to drive the headers.
    pub sort_config: UseTableSortableConfig,
    plan: SortPlan<T>,
}

impl<T: Clone> UseTableSortableStateResult<T> {
    /// Apply this render's comparisons to a second data set, subset, or tree sibling group.
    pub fn apply_sort(&self, data: Rc<[T]>) -> Rc<[T]> {
        self.plan.apply(data, &self.sort)
    }
}

struct SortPlan<T> {
    value: for<'a> fn(&'a T, &str) -> TableSortValue<'a>,
    comparators: HashMap<String, TableSortComparator<T>>,
    collator: Rc<NumericCollator>,
}

impl<T: Clone> SortPlan<T> {
    fn apply(&self, data: Rc<[T]>, sort: &[TableSortEntry]) -> Rc<[T]> {
        if sort.is_empty() {
            return data;
        }
        let mut sorted = data.to_vec();
        sorted.sort_by(|left, right| {
            for entry in sort {
                let order = match self.comparators.get(&entry.sort_key) {
                    Some(compare) => compare(left, right),
                    None => self.compare_values(
                        (self.value)(left, &entry.sort_key),
                        (self.value)(right, &entry.sort_key),
                    ),
                };
                if order != Ordering::Equal {
                    return match entry.direction {
                        TableSortDirection::Ascending => order,
                        TableSortDirection::Descending => order.reverse(),
                    };
                }
            }
            Ordering::Equal
        });
        sorted.into()
    }

    fn compare_values(&self, left: TableSortValue<'_>, right: TableSortValue<'_>) -> Ordering {
        match (left.is_missing(), right.is_missing()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => match (left, right) {
                (TableSortValue::Number(left), TableSortValue::Number(right)) => {
                    left.partial_cmp(&right).unwrap_or(Ordering::Equal)
                }
                _ => self.collator.compare(&left.as_text(), &right.as_text()),
            },
        }
    }
}

struct SortMemo<T> {
    data: Rc<[T]>,
    locale: String,
    sort: TableSortState,
    sorted_data: Rc<[T]>,
    collator: Rc<NumericCollator>,
}

/// Sort a complete local data set without modifying it. Ties retain input order.
/// The browser uses the active provider's numeric `Intl.Collator` for text;
/// native builds use a locale-independent natural sort instead.
///
/// As upstream, changing only the comparators does not invalidate the main result;
/// replace `data` to refresh it when comparison rules change. `apply_sort` always
/// uses the comparisons supplied in the render that returned it.
/// For server-paginated data use `use_table_sortable` alone and sort on the server.
pub fn use_table_sortable_state<T: Clone + 'static>(
    config: UseTableSortableStateConfig<T>,
) -> UseTableSortableStateResult<T> {
    let UseTableSortableStateConfig {
        data,
        value,
        ownership,
        comparators,
        allow_unsorted_state,
        is_multi_sort_enabled,
    } = config;
    let mut local_sort = use_signal(|| match &ownership {
        TableSortOwnership::Uncontrolled { default_sort } => default_sort.clone(),
        _ => Vec::new(),
    });
    let (sort, controlled_change) = match ownership {
        TableSortOwnership::Controlled {
            sort,
            on_sort_change,
        } => (sort, Some(on_sort_change)),
        _ => (local_sort.read().clone(), None),
    };
    let on_sort_change = use_callback(move |next| {
        if let Some(handler) = controlled_change {
            handler.call(next);
        } else {
            local_sort.set(next);
        }
    });
    let locale = use_locale();
    let cache = use_hook(|| Rc::new(RefCell::new(None::<SortMemo<T>>)));
    let (collator, cached) = cache
        .borrow()
        .as_ref()
        .filter(|memo| memo.locale == locale)
        .map_or_else(
            || (Rc::new(NumericCollator::new(&locale)), None),
            |memo| {
                let sorted_data = (Rc::ptr_eq(&memo.data, &data) && memo.sort == sort)
                    .then(|| Rc::clone(&memo.sorted_data));
                (Rc::clone(&memo.collator), sorted_data)
            },
        );
    let plan = SortPlan {
        value,
        comparators,
        collator,
    };
    let sorted_data = cached.unwrap_or_else(|| {
        let sorted_data = plan.apply(Rc::clone(&data), &sort);
        cache.replace(Some(SortMemo {
            data,
            locale,
            sort: sort.clone(),
            sorted_data: Rc::clone(&sorted_data),
            collator: Rc::clone(&plan.collator),
        }));
        sorted_data
    });
    let sort_config = UseTableSortableConfig {
        sort: sort.clone(),
        on_sort_change,
        allow_unsorted_state,
        is_multi_sort_enabled,
    };
    UseTableSortableStateResult {
        sorted_data,
        sort,
        sort_config,
        plan,
    }
}
