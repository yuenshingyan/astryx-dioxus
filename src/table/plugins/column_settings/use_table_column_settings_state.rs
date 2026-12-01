use std::collections::HashSet;

use dioxus::prelude::EventHandler;

use super::use_table_column_settings::ColumnSettingsOption;

/// Caller-owned column visibility and ordering inputs, also accepted by the column settings plugin.
#[derive(Clone, PartialEq)]
pub struct UseTableColumnSettingsStateConfig {
    /// Available column metadata in picker and show-all order.
    pub columns: Vec<ColumnSettingsOption>,
    /// Currently visible keys in display order. Include essential keys to render them.
    pub active_column_keys: Vec<String>,
    /// Receives requested orders; the caller decides whether to apply them.
    pub on_change_active_column_keys: EventHandler<Vec<String>>,
    /// Optional reset order. Omit to reset to all columns in metadata order.
    pub default_column_keys: Option<Vec<String>>,
}

impl UseTableColumnSettingsStateConfig {
    pub(super) fn column_keys(&self) -> impl Iterator<Item = &str> {
        self.columns.iter().map(|column| column.key.as_str())
    }

    fn always_visible_keys(&self) -> impl Iterator<Item = &str> {
        self.columns
            .iter()
            .filter(|column| column.is_always_visible)
            .map(|column| column.key.as_str())
    }

    pub(super) fn include_always_visible<'a>(
        &'a self,
        keys: impl Iterator<Item = &'a str>,
    ) -> Vec<String> {
        let mut seen = HashSet::new();
        keys.chain(self.always_visible_keys())
            .filter(|key| seen.insert(*key))
            .map(str::to_owned)
            .collect()
    }

    pub(super) fn is_column_active(&self, key: &str) -> bool {
        self.active_column_keys.iter().any(|active| active == key)
    }

    pub(super) fn toggled_keys(&self, key: &str) -> Vec<String> {
        let mut next = self.active_column_keys.clone();
        if self.is_column_active(key) {
            next.retain(|active| active != key);
        } else {
            next.push(key.to_owned());
        }
        next
    }
}

/// Renderer-agnostic commands bound to the caller's current configuration.
///
/// Commands request changes without updating this snapshot. Rebind it when the
/// caller renders with new inputs.
#[derive(Clone, PartialEq)]
pub struct TableColumnSettingsState(UseTableColumnSettingsStateConfig);

impl TableColumnSettingsState {
    /// Read the original inputs for a custom picker or pass a clone to `use_table_column_settings`.
    pub fn column_settings_config(&self) -> &UseTableColumnSettingsStateConfig {
        &self.0
    }

    /// Read the caller's keys unchanged, in display order.
    pub fn active_column_keys(&self) -> &[String] {
        &self.0.active_column_keys
    }

    /// Whether the caller currently includes this key in the visible order.
    pub fn is_column_active(&self, key: &str) -> bool {
        self.0.is_column_active(key)
    }

    /// Whether this key is not marked always visible. Use a configured key for picker controls.
    pub fn is_column_toggleable(&self, key: &str) -> bool {
        !self
            .0
            .always_visible_keys()
            .any(|essential| essential == key)
    }

    /// Remove an active key or append an inactive key. Always-visible keys are ignored.
    pub fn toggle_column(&self, key: &str) {
        if self.is_column_toggleable(key) {
            self.0
                .on_change_active_column_keys
                .call(self.0.toggled_keys(key));
        }
    }

    /// Request all configured keys in metadata order.
    pub fn show_all_columns(&self) {
        self.0
            .on_change_active_column_keys
            .call(self.0.column_keys().map(str::to_owned).collect());
    }

    /// Restore the supplied defaults exactly, including an explicitly empty list.
    /// When no defaults were supplied, request every configured key.
    pub fn reset_to_default(&self) {
        if let Some(keys) = &self.0.default_column_keys {
            self.0.on_change_active_column_keys.call(keys.clone());
        } else {
            self.show_all_columns();
        }
    }

    /// Request keys in input order, keeping the first occurrence of each string
    /// and appending missing always-visible keys in metadata order.
    pub fn set_active_column_keys(&self, keys: Vec<String>) {
        let next = self
            .0
            .include_always_visible(keys.iter().map(String::as_str));
        self.0.on_change_active_column_keys.call(next);
    }
}

/// Bind controlled column settings commands for any picker UI.
pub fn use_table_column_settings_state(
    config: UseTableColumnSettingsStateConfig,
) -> TableColumnSettingsState {
    TableColumnSettingsState(config)
}
