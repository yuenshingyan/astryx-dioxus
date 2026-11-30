use std::collections::{HashMap, HashSet};

use dioxus::prelude::EventHandler;

use crate::SelectorChoice;

/// Metadata for an available column, independent of its header and cell rendering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnSettingsOption {
    /// Unique, nonblank key matching the table column's key.
    pub key: String,
    /// Human-readable name for the picker.
    pub label: String,
    /// Disable hiding this column from the picker.
    pub is_always_visible: bool,
    /// Optional group heading for a picker that supports groups.
    pub group: Option<String>,
}

impl ColumnSettingsOption {
    /// Create a toggleable, ungrouped column.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            is_always_visible: false,
            group: None,
        }
    }
}

/// Controlled configuration for the column settings plugin.
#[derive(Clone, PartialEq)]
pub struct UseTableColumnSettingsConfig {
    /// All available columns, in the order used by the picker and the fallback reset.
    pub columns: Vec<ColumnSettingsOption>,
    /// Currently visible keys, in display order. Include essential keys here to render them.
    pub active_column_keys: Vec<String>,
    /// Reports the requested order and visibility; the caller decides whether to apply it.
    pub on_change_active_column_keys: EventHandler<Vec<String>>,
    /// Optional reset order and selection. Omit to reset to all available columns.
    pub default_column_keys: Option<Vec<String>>,
}

/// Headless transform and picker helpers for caller-owned table columns.
#[derive(Clone, PartialEq)]
pub struct TableColumnSettings(UseTableColumnSettingsConfig);

impl TableColumnSettings {
    /// Available metadata for custom pickers, including each column's optional group.
    pub fn columns(&self) -> &[ColumnSettingsOption] {
        &self.0.columns
    }

    /// Read the controlled keys as supplied by the caller.
    pub fn active_column_keys(&self) -> &[String] {
        &self.0.active_column_keys
    }

    /// Select caller-supplied columns in active-key order without changing the input.
    /// A key missing from the input is skipped; repeated keys use their first occurrence.
    pub fn filter_columns<'a, T>(&self, columns: &'a [T], key: impl Fn(&T) -> &str) -> Vec<&'a T> {
        let mut by_key = HashMap::with_capacity(columns.len());
        for column in columns {
            by_key.entry(key(column)).or_insert(column);
        }
        self.active_column_keys()
            .iter()
            .filter_map(|key| by_key.remove(key.as_str()))
            .collect()
    }

    /// Build options in definition order for `MultiSelector`, with essential columns disabled.
    /// `MultiSelector` accepts a flat option list; use [`Self::columns`] for group metadata.
    pub fn multi_selector_options(&self) -> Vec<SelectorChoice> {
        self.columns()
            .iter()
            .map(|column| SelectorChoice {
                value: column.key.clone(),
                label: column.label.clone(),
                is_disabled: column.is_always_visible,
            })
            .collect()
    }

    /// Whether the caller currently includes `key` in the visible order.
    pub fn is_column_active(&self, key: &str) -> bool {
        self.active_column_keys().iter().any(|active| active == key)
    }

    /// Whether `key` refers to a known, nonessential column.
    pub fn is_column_toggleable(&self, key: &str) -> bool {
        self.columns()
            .iter()
            .any(|column| column.key == key && !column.is_always_visible)
    }

    /// Remove an active key or append an inactive one. Essential and unknown keys are ignored.
    pub fn toggle_column(&self, key: &str) {
        if !self.is_column_toggleable(key) {
            return;
        }
        let mut next = self.active_column_keys().to_vec();
        if self.is_column_active(key) {
            next.retain(|active| active != key);
        } else {
            next.push(key.to_owned());
        }
        self.set_active_column_keys(next);
    }

    /// Request an ordered set from a picker or a reorder control.
    /// Ignore unknown and repeated keys; append missing essential keys in definition order.
    pub fn set_active_column_keys(&self, keys: Vec<String>) {
        self.request_keys(keys.iter().map(String::as_str));
    }

    /// Request the specified defaults, or every available key if no defaults were supplied.
    /// Essential keys missing from an explicit default set are appended.
    pub fn reset_to_default(&self) {
        match &self.0.default_column_keys {
            Some(keys) => self.request_keys(keys.iter().map(String::as_str)),
            None => self.request_keys(self.columns().iter().map(|column| column.key.as_str())),
        }
    }

    fn request_keys<'a>(&'a self, keys: impl Iterator<Item = &'a str>) {
        let available: HashSet<_> = self
            .columns()
            .iter()
            .map(|column| column.key.as_str())
            .collect();
        let essential = self
            .columns()
            .iter()
            .filter(|column| column.is_always_visible)
            .map(|column| column.key.as_str());
        let mut seen = HashSet::new();
        let next = keys
            .filter(|key| available.contains(key))
            .chain(essential)
            .filter(|key| seen.insert(*key))
            .map(str::to_owned)
            .collect();
        self.0.on_change_active_column_keys.call(next);
    }
}

/// Bind a column transform and picker commands to the current controlled configuration.
/// Blank metadata keys are ignored and the first definition for each key wins.
pub fn use_table_column_settings(mut config: UseTableColumnSettingsConfig) -> TableColumnSettings {
    let mut seen = HashSet::new();
    config
        .columns
        .retain(|column| !column.key.trim().is_empty() && seen.insert(column.key.clone()));
    TableColumnSettings(config)
}
