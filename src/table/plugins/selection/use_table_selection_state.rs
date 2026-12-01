use std::collections::HashSet;
use std::fmt;
use std::rc::Rc;

use dioxus::prelude::*;

use super::use_table_selection::{TableSelectAll, TableSelectItem, TableSelectionCallbacks};

/// String conversion for fields that can serve as a named selection ID.
/// Rust has no runtime field reflection; implement this on your row type to use a property name.
pub trait TableSelectionProperties {
    /// Return the field's string ID, or `None` if the property is not available.
    fn selection_property(&self, name: &str) -> Option<String>;
}

/// Extracts a stable, unique string ID from a row.
pub struct TableSelectionIdKey<T>(IdKey<T>);

enum IdKey<T> {
    Property {
        name: String,
        get: fn(&T, &str) -> Option<String>,
    },
    Function(Box<dyn Fn(&T) -> String>),
}

impl<T> TableSelectionIdKey<T> {
    /// Use a function to derive each row's ID.
    pub fn function(get: impl Fn(&T) -> String + 'static) -> Self {
        Self(IdKey::Function(Box::new(get)))
    }

    /// Use the named property exposed by the row type.
    pub fn property(name: impl Into<String>) -> Self
    where
        T: TableSelectionProperties,
    {
        Self(IdKey::Property {
            name: name.into(),
            get: T::selection_property,
        })
    }

    fn get(&self, item: &T) -> Option<String> {
        match &self.0 {
            IdKey::Property { name, get } => get(item, name),
            IdKey::Function(get) => Some(get(item)),
        }
    }
}

/// A predicate evaluated against a table row.
pub type TableSelectionPredicate<T> = Box<dyn Fn(&T) -> bool>;

/// A state-setter operation. Apply it to the caller's latest controlled keys.
pub type TableSelectionUpdate = Box<dyn FnOnce(&mut HashSet<String>)>;

/// Required controlled inputs and optional row predicates for table selection.
pub struct UseTableSelectionStateConfig<'a, T> {
    /// All rows in the current table view, not just the mounted portion of that view.
    pub data: &'a [T],
    /// Stable key shared with the table's row identity.
    pub id_key: TableSelectionIdKey<T>,
    /// Snapshot of the caller's complete selection, including keys outside this view.
    pub selected_keys: HashSet<String>,
    /// Apply an update to the caller's current selection or reject the change.
    pub set_selected_keys: EventHandler<TableSelectionUpdate>,
    /// Whether a row has a checkbox; `None` means every row is selectable.
    pub get_is_item_selectable: Option<TableSelectionPredicate<T>>,
    /// Whether a row's checkbox is interactive; `None` means every row is enabled.
    pub get_is_item_enabled: Option<TableSelectionPredicate<T>>,
}

/// The two outputs of [`use_table_selection_state`].
pub struct UseTableSelectionStateResult<T> {
    /// Selection queries and commands for table-selection behavior.
    pub selection_config: UseTableSelectionConfig<T>,
    /// Complete selection for the toolbar or other selection-aware UI.
    pub selection_state: TableSelectionState,
}

/// Invalid row identities supplied to [`use_table_selection_state`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidTableSelectionData {
    /// The row did not expose the requested ID property.
    MissingIdProperty { row_index: usize },
    /// Another row already used the same ID.
    DuplicateId { row_index: usize },
}

impl fmt::Display for InvalidTableSelectionData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingIdProperty { row_index } => {
                write!(
                    f,
                    "Table selection row {row_index} is missing the ID property"
                )
            }
            Self::DuplicateId { row_index } => {
                write!(f, "Table selection row {row_index} uses a duplicate ID")
            }
        }
    }
}

impl std::error::Error for InvalidTableSelectionData {}

/// The controlled selection contract for table-selection behavior.
pub struct UseTableSelectionConfig<T> {
    id_key: TableSelectionIdKey<T>,
    get_is_item_selectable: Option<TableSelectionPredicate<T>>,
    get_is_item_enabled: Option<TableSelectionPredicate<T>>,
    selected_keys: Rc<HashSet<String>>,
    actionable_keys: Rc<HashSet<String>>,
    selected_actionable_count: usize,
    set_selected_keys: EventHandler<TableSelectionUpdate>,
}

impl<T> UseTableSelectionConfig<T> {
    /// Whether the row should show a checkbox.
    pub fn get_is_item_selectable(&self, item: &T) -> bool {
        self.get_is_item_selectable
            .as_ref()
            .is_none_or(|get| get(item))
    }

    /// Whether the row's checkbox should be interactive.
    pub fn get_is_item_enabled(&self, item: &T) -> bool {
        self.get_is_item_enabled
            .as_ref()
            .is_none_or(|get| get(item))
    }

    /// Whether this row is in the controlled selection, even if it is disabled.
    pub fn get_is_item_selected(&self, item: &T) -> bool {
        self.id_key
            .get(item)
            .is_some_and(|id| self.selected_keys.contains(&id))
    }

    /// Whether at least one row is actionable and all actionable rows are selected.
    pub fn get_is_all_selected(&self) -> bool {
        !self.actionable_keys.is_empty()
            && self.selected_actionable_count == self.actionable_keys.len()
    }

    /// Whether some, but not all, actionable rows are selected.
    pub fn get_is_indeterminate(&self) -> bool {
        self.selected_actionable_count > 0
            && self.selected_actionable_count < self.actionable_keys.len()
    }

    /// Update one row. The caller should offer this action only for enabled, selectable rows.
    pub fn on_select_item(&self, item: &T, is_selected: bool) {
        let Some(id) = self.id_key.get(item) else {
            return;
        };
        self.set_selected_keys.call(Box::new(move |keys| {
            if is_selected {
                keys.insert(id);
            } else {
                keys.remove(&id);
            }
        }));
    }

    /// Select or deselect actionable rows without changing any other key.
    pub fn on_select_all(&self, is_all_selected: bool) {
        let actionable = Rc::clone(&self.actionable_keys);
        self.set_selected_keys.call(Box::new(move |keys| {
            // Apply the rendered view's scope to the latest controlled set, not a stale snapshot.
            if is_all_selected {
                keys.extend(actionable.iter().cloned());
            } else {
                keys.retain(|id| !actionable.contains(id));
            }
        }));
    }
}

impl<T: 'static> From<UseTableSelectionConfig<T>> for TableSelectionCallbacks<T> {
    fn from(config: UseTableSelectionConfig<T>) -> Self {
        let config = Rc::new(config);
        let (item, select_item, all, select_all, mixed, selectable, enabled) = (
            Rc::clone(&config),
            Rc::clone(&config),
            Rc::clone(&config),
            Rc::clone(&config),
            Rc::clone(&config),
            Rc::clone(&config),
            config,
        );
        Self {
            get_is_item_selected: Box::new(move |row| item.get_is_item_selected(row)),
            on_select_item: Box::new(move |TableSelectItem { item, is_selected }| {
                select_item.on_select_item(item, is_selected);
            }),
            on_select_all: Box::new(move |TableSelectAll { is_all_selected }| {
                select_all.on_select_all(is_all_selected);
            }),
            get_is_all_selected: Box::new(move || all.get_is_all_selected()),
            get_is_indeterminate: Some(Box::new(move || mixed.get_is_indeterminate())),
            get_is_item_selectable: Some(Box::new(move |row| {
                selectable.get_is_item_selectable(row)
            })),
            get_is_item_enabled: Some(Box::new(move |row| enabled.get_is_item_enabled(row))),
            get_row_label: None,
            has_row_highlight: None,
        }
    }
}

/// A read-only snapshot and complete clear action for selection-aware UI.
#[derive(Clone, PartialEq)]
pub struct TableSelectionState {
    selected_keys: Rc<HashSet<String>>,
    set_selected_keys: EventHandler<TableSelectionUpdate>,
}

impl TableSelectionState {
    /// Complete controlled selection, including keys outside the current view.
    pub fn selected_keys(&self) -> &HashSet<String> {
        &self.selected_keys
    }

    /// Number of keys in the complete selection.
    pub fn selected_count(&self) -> usize {
        self.selected_keys.len()
    }

    /// Whether any key is selected.
    pub fn has_selection(&self) -> bool {
        !self.selected_keys.is_empty()
    }

    /// Clear the complete selection, including frozen keys and keys outside the view.
    pub fn clear_selection(&self) {
        self.set_selected_keys.call(Box::new(HashSet::clear));
    }
}

/// Derive controlled selection behavior from all the data supplied to the current view.
/// Pass filtered data if bulk selection should only affect the filtered view.
///
/// # Errors
/// Returns an error if a row is missing its named ID property or shares an ID with another row.
pub fn use_table_selection_state<T>(
    config: UseTableSelectionStateConfig<'_, T>,
) -> Result<UseTableSelectionStateResult<T>, InvalidTableSelectionData> {
    let UseTableSelectionStateConfig {
        data,
        id_key,
        selected_keys,
        set_selected_keys,
        get_is_item_selectable,
        get_is_item_enabled,
    } = config;
    let mut seen = HashSet::with_capacity(data.len());
    let mut actionable_keys = HashSet::new();
    for (row_index, item) in data.iter().enumerate() {
        let id = id_key
            .get(item)
            .ok_or(InvalidTableSelectionData::MissingIdProperty { row_index })?;
        if !seen.insert(id.clone()) {
            return Err(InvalidTableSelectionData::DuplicateId { row_index });
        }
        if get_is_item_selectable.as_ref().is_none_or(|get| get(item))
            && get_is_item_enabled.as_ref().is_none_or(|get| get(item))
        {
            actionable_keys.insert(id);
        }
    }
    let selected_actionable_count = actionable_keys.intersection(&selected_keys).count();
    let selected_keys = Rc::new(selected_keys);
    Ok(UseTableSelectionStateResult {
        selection_config: UseTableSelectionConfig {
            id_key,
            get_is_item_selectable,
            get_is_item_enabled,
            selected_keys: Rc::clone(&selected_keys),
            actionable_keys: Rc::new(actionable_keys),
            selected_actionable_count,
            set_selected_keys,
        },
        selection_state: TableSelectionState {
            selected_keys,
            set_selected_keys,
        },
    })
}
